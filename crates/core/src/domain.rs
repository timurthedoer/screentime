//! Reduces address bar text to a site name. Paths, queries, ports and
//! credentials never leave this module.

use url::{Host, Url};

/// Domains that host several unrelated products. For these the full host name
/// is kept, so mail.google.com and docs.google.com stay separate sites. All
/// other hosts are reduced to the registrable domain.
const MULTI_SERVICE: &[&str] = &[
    "google.com",
    "yandex.ru",
    "yandex.com",
    "mail.ru",
    "microsoft.com",
    "office.com",
    "live.com",
    "apple.com",
    "amazon.com",
];

/// Returns the site for the current address bar text, or `None` when it is not
/// a web address (search text, empty tab, internal browser page, local file).
pub fn from_address_bar(text: &str) -> Option<String> {
    let text = text.trim();
    if text.is_empty() || text.chars().any(char::is_whitespace) {
        return None;
    }
    let rest = match text.split_once("://") {
        Some((scheme, rest))
            if scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https") =>
        {
            rest
        }
        // A scheme-less address may carry another URL in its query.
        Some((before, _)) if before.contains(['/', '?', '#']) => text,
        Some(_) => return None,
        None => text,
    };

    let url = Url::parse(&format!("http://{rest}")).ok()?;
    match url.host()? {
        Host::Domain(host) => {
            let host = host.trim_end_matches('.');
            if host == "localhost" {
                return Some(host.into());
            }
            let known = psl::suffix(host.as_bytes()).is_some_and(|s| s.is_known());
            if !known || !url.username().is_empty() {
                return None;
            }
            site_of(host)
        }
        // "5" parses as 0.0.0.5; only accept addresses written out in full.
        Host::Ipv4(ip) => rest.starts_with(&ip.to_string()).then(|| ip.to_string()),
        Host::Ipv6(ip) => Some(format!("[{ip}]")),
    }
}

fn site_of(ascii_host: &str) -> Option<String> {
    let registrable = psl::domain_str(ascii_host)?;
    let site = if MULTI_SERVICE.contains(&registrable) {
        ascii_host
            .strip_prefix("www.")
            .or_else(|| ascii_host.strip_prefix("m."))
            .unwrap_or(ascii_host)
    } else {
        registrable
    };
    let (unicode, result) = idna::domain_to_unicode(site);
    Some(if result.is_ok() { unicode } else { site.into() })
}

/// `docs.google.com` -> `docs.google.com`, `google.com`, `com`
pub fn self_and_parents(site: &str) -> impl Iterator<Item = &str> {
    std::iter::successors(Some(site), |s| s.split_once('.').map(|(_, rest)| rest))
}

#[cfg(test)]
mod tests {
    use super::from_address_bar;

    fn site(text: &str) -> Option<String> {
        from_address_bar(text)
    }

    #[test]
    fn keeps_only_the_domain() {
        for text in [
            "https://www.youtube.com/watch?v=abc&t=10s#comments",
            "youtube.com/watch?v=abc",
            "HTTPS://YouTube.com",
            "m.youtube.com",
            "youtube.com:443/feed",
        ] {
            assert_eq!(site(text).as_deref(), Some("youtube.com"), "{text}");
        }
    }

    #[test]
    fn groups_subdomains_of_ordinary_sites() {
        assert_eq!(
            site("ru.wikipedia.org/wiki/Москва").as_deref(),
            Some("wikipedia.org")
        );
        assert_eq!(site("news.bbc.co.uk/1").as_deref(), Some("bbc.co.uk"));
    }

    #[test]
    fn separates_services_of_large_portals() {
        assert_eq!(
            site("https://mail.google.com/mail/u/0/#inbox").as_deref(),
            Some("mail.google.com")
        );
        assert_eq!(
            site("www.google.com/search?q=secret").as_deref(),
            Some("google.com")
        );
        assert_eq!(
            site("music.yandex.ru/home").as_deref(),
            Some("music.yandex.ru")
        );
        assert_eq!(site("e.mail.ru/inbox").as_deref(), Some("e.mail.ru"));
    }

    #[test]
    fn separates_sites_on_shared_hosting() {
        assert_eq!(
            site("alice.github.io/blog").as_deref(),
            Some("alice.github.io")
        );
    }

    #[test]
    fn handles_cyrillic_domains() {
        assert_eq!(
            site("https://президент.рф/news").as_deref(),
            Some("президент.рф")
        );
        assert_eq!(
            site("xn--d1abbgf6aiiy.xn--p1ai").as_deref(),
            Some("президент.рф")
        );
    }

    #[test]
    fn ignores_everything_that_is_not_a_site() {
        for text in [
            "",
            "  ",
            "how to cook rice",
            "youtube",
            "main.cpp",
            "5",
            "3.14",
            "about:blank",
            "chrome://settings",
            "edge://newtab/",
            "file:///C:/Users/me/secret.pdf",
            "chrome-extension://abcdef/index.html",
            "view-source:https://example.com",
            "user@example.com",
        ] {
            assert_eq!(site(text), None, "{text}");
        }
    }

    #[test]
    fn nested_url_in_query_is_not_mistaken_for_a_scheme() {
        assert_eq!(
            site("example.com/login?next=https://other.com/a").as_deref(),
            Some("example.com")
        );
    }

    #[test]
    fn supports_local_addresses() {
        assert_eq!(site("localhost:3000/app").as_deref(), Some("localhost"));
        assert_eq!(
            site("http://192.168.1.1/admin").as_deref(),
            Some("192.168.1.1")
        );
    }
}
