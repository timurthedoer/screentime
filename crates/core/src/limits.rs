//! Daily time limits on an app, a site or a whole category, and the extra time
//! granted after a wait or an emergency password.

use std::collections::HashMap;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::categories::Category;
use crate::store::{Item, ItemId, ItemKind};

/// How long the block screen asks the user to wait before extra time.
pub const WAIT: Duration = Duration::from_secs(60);
/// Extra time granted by a completed wait or a correct password.
pub const EXTRA: Duration = Duration::from_secs(60);

pub const MIN_MINUTES: u32 = 1;
pub const MAX_MINUTES: u32 = 24 * 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LimitKind {
    App,
    Site,
    Category,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Limit {
    pub id: i64,
    pub kind: LimitKind,
    /// Set for an app or site limit.
    pub item_id: Option<ItemId>,
    /// Set for a category limit. `None` with kind Category means uncategorised.
    pub category: Option<Category>,
    /// True when the category limit is for items that have no category.
    #[serde(default)]
    pub uncategorised: bool,
    pub minutes: u32,
}

/// What the tracker currently sees in the foreground.
#[derive(Debug, Clone, Copy)]
pub struct Foreground {
    pub app: ItemId,
    pub site: Option<ItemId>,
    pub app_category: Option<Category>,
    pub site_category: Option<Category>,
}

/// Milliseconds already counted today, plus any unsaved time still in memory.
#[derive(Debug, Default, Clone)]
pub struct TodayUsage {
    pub apps: HashMap<ItemId, u64>,
    pub sites: HashMap<ItemId, u64>,
    pub categories: HashMap<CategoryKey, u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CategoryKey {
    Named(Category),
    None,
}

impl CategoryKey {
    pub fn from_category(category: Option<Category>) -> Self {
        category.map_or(Self::None, Self::Named)
    }
}

impl Limit {
    pub fn budget_ms(&self) -> u64 {
        u64::from(self.minutes) * 60_000
    }

    pub fn applies_to(&self, foreground: Foreground) -> bool {
        match self.kind {
            LimitKind::App => self.item_id == Some(foreground.app),
            LimitKind::Site => foreground.site.is_some() && self.item_id == foreground.site,
            LimitKind::Category => {
                let key = if foreground.site.is_some() {
                    CategoryKey::from_category(foreground.site_category)
                } else {
                    CategoryKey::from_category(foreground.app_category)
                };
                self.category_key() == key
            }
        }
    }

    pub fn category_key(&self) -> CategoryKey {
        if self.uncategorised {
            CategoryKey::None
        } else {
            CategoryKey::from_category(self.category)
        }
    }

    pub fn used_ms(&self, usage: &TodayUsage) -> u64 {
        match self.kind {
            LimitKind::App => self
                .item_id
                .and_then(|id| usage.apps.get(&id).copied())
                .unwrap_or(0),
            LimitKind::Site => self
                .item_id
                .and_then(|id| usage.sites.get(&id).copied())
                .unwrap_or(0),
            LimitKind::Category => usage
                .categories
                .get(&self.category_key())
                .copied()
                .unwrap_or(0),
        }
    }
}

/// The first limit that the current foreground has already exhausted.
pub fn exhausted<'a>(
    limits: &'a [Limit],
    usage: &TodayUsage,
    extra_ms: &HashMap<i64, u64>,
    foreground: Foreground,
) -> Option<&'a Limit> {
    limits.iter().find(|limit| {
        if !limit.applies_to(foreground) {
            return false;
        }
        let allowed = limit.budget_ms() + extra_ms.get(&limit.id).copied().unwrap_or(0);
        limit.used_ms(usage) >= allowed
    })
}

/// Adds one usage slice to today's totals. Site time counts toward the site
/// and toward the site's category; time without a site counts toward the app
/// and the app's category. App totals always include site time spent in that
/// browser, so an app limit covers the whole program.
pub fn add_slice(
    usage: &mut TodayUsage,
    app: ItemId,
    site: Option<ItemId>,
    app_category: Option<Category>,
    site_category: Option<Category>,
    ms: u64,
) {
    *usage.apps.entry(app).or_default() += ms;
    if let Some(site) = site {
        *usage.sites.entry(site).or_default() += ms;
        *usage
            .categories
            .entry(CategoryKey::from_category(site_category))
            .or_default() += ms;
    } else {
        *usage
            .categories
            .entry(CategoryKey::from_category(app_category))
            .or_default() += ms;
    }
}

pub fn category_of(item: &Item) -> Option<Category> {
    item.category
}

pub fn validate_minutes(minutes: u32) -> bool {
    (MIN_MINUTES..=MAX_MINUTES).contains(&minutes)
}

pub fn kind_matches_item(kind: LimitKind, item: &Item) -> bool {
    match kind {
        LimitKind::App => item.kind == ItemKind::App,
        LimitKind::Site => item.kind == ItemKind::Site,
        LimitKind::Category => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app_limit(id: i64, item: ItemId, minutes: u32) -> Limit {
        Limit {
            id,
            kind: LimitKind::App,
            item_id: Some(item),
            category: None,
            uncategorised: false,
            minutes,
        }
    }

    fn site_limit(id: i64, item: ItemId, minutes: u32) -> Limit {
        Limit {
            id,
            kind: LimitKind::Site,
            item_id: Some(item),
            category: None,
            uncategorised: false,
            minutes,
        }
    }

    fn category_limit(id: i64, category: Category, minutes: u32) -> Limit {
        Limit {
            id,
            kind: LimitKind::Category,
            item_id: None,
            category: Some(category),
            uncategorised: false,
            minutes,
        }
    }

    fn fg(app: ItemId, site: Option<ItemId>, site_category: Option<Category>) -> Foreground {
        Foreground {
            app,
            site,
            app_category: Some(Category::Productivity),
            site_category,
        }
    }

    #[test]
    fn an_app_limit_blocks_that_app_only() {
        let limits = [app_limit(1, 10, 1)];
        let mut usage = TodayUsage::default();
        add_slice(&mut usage, 10, None, Some(Category::Games), None, 60_000);
        assert!(exhausted(&limits, &usage, &HashMap::new(), fg(10, None, None)).is_some());
        assert!(exhausted(&limits, &usage, &HashMap::new(), fg(11, None, None)).is_none());
    }

    #[test]
    fn a_site_limit_blocks_that_site_inside_the_browser() {
        let limits = [site_limit(1, 20, 1)];
        let mut usage = TodayUsage::default();
        add_slice(
            &mut usage,
            10,
            Some(20),
            Some(Category::Productivity),
            Some(Category::Entertainment),
            60_000,
        );
        assert!(exhausted(
            &limits,
            &usage,
            &HashMap::new(),
            fg(10, Some(20), Some(Category::Entertainment))
        )
        .is_some());
        assert!(exhausted(
            &limits,
            &usage,
            &HashMap::new(),
            fg(10, Some(21), Some(Category::Social))
        )
        .is_none());
    }

    #[test]
    fn a_category_limit_uses_the_site_category_when_a_site_is_open() {
        let limits = [category_limit(1, Category::Entertainment, 1)];
        let mut usage = TodayUsage::default();
        add_slice(
            &mut usage,
            10,
            Some(20),
            Some(Category::Productivity),
            Some(Category::Entertainment),
            60_000,
        );
        assert!(exhausted(
            &limits,
            &usage,
            &HashMap::new(),
            fg(10, Some(20), Some(Category::Entertainment))
        )
        .is_some());
        assert!(exhausted(&limits, &usage, &HashMap::new(), fg(10, None, None)).is_none());
    }

    #[test]
    fn extra_time_raises_the_allowance() {
        let limits = [app_limit(1, 10, 1)];
        let mut usage = TodayUsage::default();
        add_slice(&mut usage, 10, None, None, None, 60_000);
        let extra = HashMap::from([(1, 60_000)]);
        assert!(exhausted(&limits, &usage, &extra, fg(10, None, None)).is_none());
        add_slice(&mut usage, 10, None, None, None, 60_000);
        assert!(exhausted(&limits, &usage, &extra, fg(10, None, None)).is_some());
    }

    #[test]
    fn unused_time_does_not_block() {
        let limits = [app_limit(1, 10, 2)];
        let mut usage = TodayUsage::default();
        add_slice(&mut usage, 10, None, None, None, 60_000);
        assert!(exhausted(&limits, &usage, &HashMap::new(), fg(10, None, None)).is_none());
    }
}
