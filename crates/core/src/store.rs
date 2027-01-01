//! SQLite storage. Usage is kept as milliseconds per local hour, app and site;
//! no visit log, window titles or URLs are ever written.

use std::collections::HashMap;
use std::path::Path;

use chrono::{Days, NaiveDate};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::accounting::Usage;
use crate::categories::{self, Category};
use crate::settings::Settings;

pub type ItemId = i64;

/// What was in the foreground: an app and, for browsers, the open site.
/// Both are stored, so limits can later apply to either of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Target {
    pub app: ItemId,
    pub site: Option<ItemId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ItemKind {
    App,
    Site,
}

impl ItemKind {
    fn id(self) -> &'static str {
        match self {
            ItemKind::App => "app",
            ItemKind::Site => "site",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub id: ItemId,
    pub kind: ItemKind,
    pub key: String,
    pub name: String,
    /// `None` means uncategorised.
    pub category: Option<Category>,
    pub default_category: Option<Category>,
    pub has_icon: bool,
}

/// One bar piece: day offset within the week, hour, app, site (0 = none), ms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Row(pub u8, pub u8, pub ItemId, pub ItemId, pub u64);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Week {
    pub start: NaiveDate,
    pub rows: Vec<Row>,
    pub items: Vec<Item>,
    pub previous_total_ms: u64,
    pub first_day: Option<NaiveDate>,
}

pub struct Store {
    db: Connection,
    ids: HashMap<(ItemKind, String), ItemId>,
}

pub type Result<T> = rusqlite::Result<T>;

const MIGRATIONS: &[&str] = &["
    CREATE TABLE items (
        id       INTEGER PRIMARY KEY,
        kind     TEXT NOT NULL CHECK (kind IN ('app', 'site')),
        key      TEXT NOT NULL,
        name     TEXT NOT NULL,
        path     TEXT NOT NULL DEFAULT '',
        category TEXT,
        icon     BLOB,
        UNIQUE (kind, key)
    );
    CREATE TABLE usage (
        day     TEXT    NOT NULL,
        hour    INTEGER NOT NULL,
        app_id  INTEGER NOT NULL REFERENCES items (id),
        site_id INTEGER NOT NULL DEFAULT 0,
        ms      INTEGER NOT NULL,
        PRIMARY KEY (day, hour, app_id, site_id)
    ) WITHOUT ROWID;
    CREATE TABLE settings (
        key   TEXT PRIMARY KEY,
        value TEXT NOT NULL
    ) WITHOUT ROWID;
"];

impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        let db = Connection::open(path)?;
        db.pragma_update(None, "journal_mode", "WAL")?;
        db.pragma_update(None, "synchronous", "NORMAL")?;
        Self::with_connection(db)
    }

    pub fn open_in_memory() -> Result<Self> {
        Self::with_connection(Connection::open_in_memory()?)
    }

    fn with_connection(mut db: Connection) -> Result<Self> {
        let version: usize = db.pragma_query_value(None, "user_version", |r| r.get(0))?;
        for (index, sql) in MIGRATIONS.iter().enumerate().skip(version) {
            let tx = db.transaction()?;
            tx.execute_batch(sql)?;
            tx.pragma_update(None, "user_version", index + 1)?;
            tx.commit()?;
        }
        Ok(Self {
            db,
            ids: HashMap::new(),
        })
    }

    /// Returns the id for an app or site, creating it on first use.
    pub fn item(&mut self, kind: ItemKind, key: &str, name: &str, path: &str) -> Result<ItemId> {
        if let Some(id) = self.ids.get(&(kind, key.to_owned())) {
            return Ok(*id);
        }
        let id = self.db.query_row(
            "INSERT INTO items (kind, key, name, path) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (kind, key) DO UPDATE SET name = excluded.name, path = excluded.path
             RETURNING id",
            params![kind.id(), key, name, path],
            |r| r.get(0),
        )?;
        self.ids.insert((kind, key.to_owned()), id);
        Ok(id)
    }

    pub fn icon(&self, id: ItemId) -> Result<Option<Vec<u8>>> {
        self.db
            .query_row("SELECT icon FROM items WHERE id = ?1", [id], |r| r.get(0))
            .optional()
            .map(Option::flatten)
    }

    pub fn set_icon(&self, id: ItemId, png: &[u8]) -> Result<()> {
        self.db
            .execute("UPDATE items SET icon = ?2 WHERE id = ?1", params![id, png])?;
        Ok(())
    }

    /// `None` marks the item as uncategorised. Choosing the default category
    /// removes the override, so later improvements of the defaults apply.
    pub fn set_category(&self, id: ItemId, category: Option<Category>) -> Result<()> {
        let (kind, key, path): (String, String, String) = self.db.query_row(
            "SELECT kind, key, path FROM items WHERE id = ?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )?;
        let stored = (category != default_category(&kind, &key, &path))
            .then(|| category.map_or(UNCATEGORISED, Category::id));
        self.db.execute(
            "UPDATE items SET category = ?2 WHERE id = ?1",
            params![id, stored],
        )?;
        Ok(())
    }

    pub fn add_usage(&mut self, usage: &Usage<Target>) -> Result<()> {
        let tx = self.db.transaction()?;
        {
            let mut insert = tx.prepare_cached(
                "INSERT INTO usage (day, hour, app_id, site_id, ms) VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT (day, hour, app_id, site_id) DO UPDATE SET ms = ms + excluded.ms",
            )?;
            for (bucket, len) in usage {
                insert.execute(params![
                    bucket.day.to_string(),
                    bucket.hour,
                    bucket.target.app,
                    bucket.target.site.unwrap_or(0),
                    len.as_millis() as i64,
                ])?;
            }
        }
        tx.commit()
    }

    pub fn week(&self, start: NaiveDate) -> Result<Week> {
        let end = start + Days::new(7);
        let mut rows = Vec::new();
        let mut query = self.db.prepare_cached(
            "SELECT day, hour, app_id, site_id, ms FROM usage
             WHERE day >= ?1 AND day < ?2 ORDER BY day, hour, app_id, site_id",
        )?;
        let mut cursor = query.query(params![start.to_string(), end.to_string()])?;
        while let Some(r) = cursor.next()? {
            let day: String = r.get(0)?;
            let Ok(day) = day.parse::<NaiveDate>() else {
                continue;
            };
            rows.push(Row(
                (day - start).num_days() as u8,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get::<_, i64>(4)?.max(0) as u64,
            ));
        }

        let mut query = self.db.prepare_cached(
            "SELECT id, kind, key, name, path, category, COALESCE(length(icon), 0) > 0 FROM items
             WHERE id IN (SELECT app_id FROM usage WHERE day >= ?1 AND day < ?2
                          UNION SELECT site_id FROM usage WHERE day >= ?1 AND day < ?2)",
        )?;
        let items = query
            .query_map(params![start.to_string(), end.to_string()], read_item)?
            .collect::<Result<_>>()?;

        let previous_total_ms = self.db.query_row(
            "SELECT COALESCE(SUM(ms), 0) FROM usage WHERE day >= ?1 AND day < ?2",
            params![(start - Days::new(7)).to_string(), start.to_string()],
            |r| r.get::<_, i64>(0),
        )? as u64;
        let first_day: Option<String> =
            self.db
                .query_row("SELECT MIN(day) FROM usage", [], |r| r.get(0))?;

        Ok(Week {
            start,
            rows,
            items,
            previous_total_ms,
            first_day: first_day.and_then(|d| d.parse().ok()),
        })
    }

    pub fn settings(&self) -> Result<Settings> {
        let json: Option<String> = self
            .db
            .query_row("SELECT value FROM settings WHERE key = 'app'", [], |r| {
                r.get(0)
            })
            .optional()?;
        Ok(json
            .and_then(|j| serde_json::from_str(&j).ok())
            .unwrap_or_default())
    }

    pub fn save_settings(&self, settings: &Settings) -> Result<()> {
        let json = serde_json::to_string(settings).expect("settings are plain data");
        self.db.execute(
            "INSERT INTO settings (key, value) VALUES ('app', ?1)
             ON CONFLICT (key) DO UPDATE SET value = excluded.value",
            [json],
        )?;
        Ok(())
    }
}

/// Stored when the user explicitly removes a category that has a default.
const UNCATEGORISED: &str = "none";

fn default_category(kind: &str, key: &str, path: &str) -> Option<Category> {
    if kind == ItemKind::Site.id() {
        categories::for_site(key)
    } else {
        categories::for_app(key, path)
    }
}

fn read_item(r: &rusqlite::Row) -> Result<Item> {
    let kind: String = r.get(1)?;
    let key: String = r.get(2)?;
    let path: String = r.get(4)?;
    let chosen: Option<String> = r.get(5)?;
    let default = default_category(&kind, &key, &path);
    Ok(Item {
        id: r.get(0)?,
        kind: if kind == ItemKind::Site.id() {
            ItemKind::Site
        } else {
            ItemKind::App
        },
        key,
        name: r.get(3)?,
        category: match chosen {
            Some(id) => Category::from_id(&id),
            None => default,
        },
        default_category: default,
        has_icon: r.get(6)?,
    })
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::accounting::Bucket;
    use crate::settings::Language;

    fn day(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, d).unwrap()
    }

    fn usage(day: NaiveDate, hour: u8, target: Target, secs: u64) -> Usage<Target> {
        Usage::from([(Bucket { day, hour, target }, Duration::from_secs(secs))])
    }

    #[test]
    fn accumulates_usage_and_returns_it_by_week() {
        let mut store = Store::open_in_memory().unwrap();
        let app = store.item(ItemKind::App, "msedge.exe", "Edge", "").unwrap();
        let site = store
            .item(ItemKind::Site, "youtube.com", "youtube.com", "")
            .unwrap();
        let target = Target {
            app,
            site: Some(site),
        };
        store.add_usage(&usage(day(29), 10, target, 60)).unwrap();
        store.add_usage(&usage(day(29), 10, target, 30)).unwrap();
        store.add_usage(&usage(day(27), 9, target, 5)).unwrap();

        let week = store.week(day(28)).unwrap();
        assert_eq!(week.rows, [Row(1, 10, app, site, 90_000)]);
        assert_eq!(week.items.len(), 2);
        assert_eq!(week.previous_total_ms, 5_000);
        assert_eq!(week.first_day, Some(day(27)));
    }

    #[test]
    fn category_override_wins_and_can_be_reset() {
        let mut store = Store::open_in_memory().unwrap();
        let app = store
            .item(ItemKind::App, "telegram.exe|telegram", "Telegram", "")
            .unwrap();
        let target = Target { app, site: None };
        store.add_usage(&usage(day(29), 10, target, 60)).unwrap();
        let category = |s: &Store| s.week(day(28)).unwrap().items[0].category;

        assert_eq!(category(&store), Some(Category::Social));
        store
            .set_category(app, Some(Category::Productivity))
            .unwrap();
        assert_eq!(category(&store), Some(Category::Productivity));
        store.set_category(app, None).unwrap();
        assert_eq!(category(&store), None);
        store.set_category(app, Some(Category::Social)).unwrap();
        assert_eq!(category(&store), Some(Category::Social));
    }

    #[test]
    fn settings_survive_reopening_and_start_in_russian() {
        let dir = std::env::temp_dir().join(format!("screentime-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.db");
        let _ = std::fs::remove_file(&path);

        let store = Store::open(&path).unwrap();
        let mut settings = store.settings().unwrap();
        assert_eq!(settings.language, Language::Ru);
        settings.language = Language::En;
        store.save_settings(&settings).unwrap();
        drop(store);

        assert_eq!(Store::open(&path).unwrap().settings().unwrap(), settings);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
