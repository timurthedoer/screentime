//! Made-up but plausible usage for trying out the charts. It is generated into
//! its own in-memory store and never mixes with real data. Today is filled up to
//! the evening whatever the time is, so that the charts are never empty.

use std::time::Duration;

use chrono::{Datelike, Days, NaiveDate, Weekday};

use crate::accounting::{Bucket, Usage};
use crate::store::{ItemKind, Result, Store, Target};

const DAYS: u64 = 35;

/// App key, display name, site (for browsers), then how strongly the entry is
/// drawn to the night, morning, working hours and the evening.
const ENTRIES: &[(&str, &str, Option<&str>, [u32; 4])] = &[
    ("telegram.exe|telegram", "Telegram", None, [6, 14, 10, 12]),
    ("discord.exe|discord", "Discord", None, [6, 1, 3, 11]),
    (
        "msedge.exe|edge",
        "Microsoft Edge",
        Some("youtube.com"),
        [14, 8, 7, 24],
    ),
    (
        "msedge.exe|edge",
        "Microsoft Edge",
        Some("vk.com"),
        [4, 7, 7, 9],
    ),
    (
        "msedge.exe|edge",
        "Microsoft Edge",
        Some("docs.google.com"),
        [0, 4, 12, 2],
    ),
    (
        "msedge.exe|edge",
        "Microsoft Edge",
        Some("wikipedia.org"),
        [1, 2, 5, 2],
    ),
    (
        "msedge.exe|edge",
        "Microsoft Edge",
        Some("github.com"),
        [0, 2, 7, 2],
    ),
    (
        "msedge.exe|edge",
        "Microsoft Edge",
        Some("ozon.ru"),
        [0, 2, 2, 4],
    ),
    (
        "msedge.exe|edge",
        "Microsoft Edge",
        Some("twitch.tv"),
        [5, 0, 1, 9],
    ),
    ("msedge.exe|edge", "Microsoft Edge", None, [1, 2, 3, 2]),
    (
        "code.exe|visual studio code",
        "Visual Studio Code",
        None,
        [1, 4, 20, 4],
    ),
    (
        "winword.exe|microsoft word",
        "Microsoft Word",
        None,
        [0, 3, 9, 1],
    ),
    ("steam.exe|steam", "Steam", None, [1, 0, 1, 3]),
    ("dota2.exe|dota 2", "Dota 2", None, [5, 0, 1, 20]),
    ("spotify.exe|spotify", "Spotify", None, [1, 5, 4, 3]),
    ("figma.exe|figma", "Figma", None, [0, 1, 6, 1]),
    (
        "msedge.exe|edge",
        "Microsoft Edge",
        Some("yandex.ru"),
        [1, 2, 3, 2],
    ),
    (
        "homebudget.exe|home budget",
        "Home Budget",
        None,
        [0, 1, 2, 2],
    ),
];

pub fn store(today: NaiveDate) -> Result<Store> {
    let mut store = Store::open_in_memory()?;
    let mut targets = Vec::new();
    for (key, name, site, _) in ENTRIES {
        targets.push(Target {
            app: store.item(ItemKind::App, key, name, "")?,
            site: match site {
                Some(domain) => Some(store.item(ItemKind::Site, domain, domain, "")?),
                None => None,
            },
        });
    }

    let mut usage = Usage::new();
    for back in 0..DAYS {
        let day = today - Days::new(back);
        let mut random = Random(day.num_days_from_ce() as u64 * 0x9E37_79B9);
        let weekend = matches!(day.weekday(), Weekday::Sat | Weekday::Sun);
        let mood = 0.7 + random.unit() * 0.55;
        for hour in 0..24u32 {
            let busy = busy_minutes(hour, weekend) * mood * (0.45 + random.unit() * 0.9);
            let minutes = if random.unit() < 0.1 {
                busy * 0.2
            } else {
                busy
            }
            .min(58.0);
            let picks: Vec<(usize, f64)> = (0..2 + random.below(3))
                .map(|_| (pick(&mut random, hour, weekend), 0.2 + random.unit()))
                .collect();
            let weights: f64 = picks.iter().map(|(_, w)| w).sum();
            for (entry, weight) in picks {
                let secs = (minutes * 60.0 * weight / weights) as u64;
                if secs > 0 {
                    *usage
                        .entry(Bucket {
                            day,
                            hour: hour as u8,
                            target: targets[entry],
                        })
                        .or_default() += Duration::from_secs(secs);
                }
            }
        }
    }
    store.add_usage(&usage)?;
    Ok(store)
}

fn busy_minutes(hour: u32, weekend: bool) -> f64 {
    match (hour, weekend) {
        (0, _) => 14.0,
        (1, true) => 9.0,
        (1..=6, _) => 0.0,
        (7, false) => 12.0,
        (7..=8, true) => 3.0,
        (8, false) => 18.0,
        (9..=12, false) => 36.0,
        (13, false) => 18.0,
        (14..=17, false) => 34.0,
        (9..=17, true) => 26.0,
        (18..=19, _) => 24.0,
        (20..=22, _) => 42.0,
        _ => 26.0,
    }
}

fn pick(random: &mut Random, hour: u32, weekend: bool) -> usize {
    let slot = match hour {
        0..=5 => 0,
        6..=8 => 1,
        9..=17 if weekend => 3,
        9..=17 => 2,
        _ => 3,
    };
    let total: u32 = ENTRIES.iter().map(|e| e.3[slot]).sum();
    let mut left = random.below(total);
    for (index, entry) in ENTRIES.iter().enumerate() {
        if left < entry.3[slot] {
            return index;
        }
        left -= entry.3[slot];
    }
    0
}

/// SplitMix64: a day always looks the same, however often demo mode is opened.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }

    fn below(&mut self, n: u32) -> u32 {
        (self.next() % u64::from(n)) as u32
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 30).unwrap()
    }

    #[test]
    fn fills_every_day_up_to_today_without_impossible_hours() {
        let store = store(today()).unwrap();
        let week = store
            .week(NaiveDate::from_ymd_opt(2026, 12, 28).unwrap())
            .unwrap();
        assert!(week.previous_total_ms > 0);

        let mut hours: HashMap<(u8, u8), u64> = HashMap::new();
        for row in &week.rows {
            assert!(row.0 <= 2, "future day: {row:?}");
            *hours.entry((row.0, row.1)).or_default() += row.4;
        }
        assert!(hours.values().all(|ms| *ms <= 3_600_000));
        for day in 0..=2 {
            let total: u64 = (0..24).filter_map(|h| hours.get(&(day, h))).sum();
            assert!(total > 2 * 3_600_000, "day {day} looks empty");
        }
    }

    #[test]
    fn is_stable_between_runs() {
        let start = NaiveDate::from_ymd_opt(2026, 12, 21).unwrap();
        let rows = || store(today()).unwrap().week(start).unwrap().rows;
        assert_eq!(rows(), rows());
    }
}
