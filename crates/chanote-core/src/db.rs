use crate::Result;
use rusqlite::Connection;
use std::path::Path;
use std::sync::{Mutex, MutexGuard};

/// Embedded migrations, applied in order. `user_version` pragma tracks progress.
const MIGRATIONS: &[(&str, &str)] = &[
    ("001_init", include_str!("../migrations/001_init.sql")),
    ("002_online", include_str!("../migrations/002_online.sql")),
    ("003_pack_prefix", include_str!("../migrations/003_pack_prefix.sql")),
    ("004_events", include_str!("../migrations/004_events.sql")),
    ("005_sync", include_str!("../migrations/005_sync.sql")),
    ("006_ro_kiri_attachment_tag", include_str!("../migrations/006_ro_kiri_attachment_tag.sql")),
    ("007_people", include_str!("../migrations/007_people.sql")),
    ("008_online_site", include_str!("../migrations/008_online_site.sql")),
];

/// Data migrations that need Rust (JSON rewriting etc.), run inside the same
/// transaction right after the SQL of the corresponding version.
fn data_migration(version: i64, tx: &rusqlite::Transaction) -> Result<()> {
    match version {
        3 => crate::migrate::pack_prefix_003(tx),
        _ => Ok(()),
    }
}

pub struct Db {
    conn: Mutex<Connection>,
    /// While set, record changes are not written to the sync outbox (applying remote
    /// changes, installing packs).
    pub(crate) sync_quiet: std::sync::atomic::AtomicBool,
}

impl Db {
    /// Open (or create) the database file and bring it up to date.
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let conn = Connection::open(path)?;
        Self::from_connection(conn)
    }

    /// Before opening a database that is about to be upgraded, keep a copy of it next to it
    /// (`<name>.before-schema-<new version>.sqlite`). Returns the copy's path, or None when
    /// there is nothing to upgrade (new file, or already current).
    pub fn copy_before_upgrade(path: &Path) -> Result<Option<std::path::PathBuf>> {
        if !path.exists() {
            return Ok(None);
        }
        let conn = Connection::open(path)?;
        let v: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        let latest = MIGRATIONS.len() as i64;
        if v == 0 || v >= latest {
            return Ok(None);
        }
        let stem = path.file_stem().and_then(|x| x.to_str()).unwrap_or("chanote");
        let dest = path.with_file_name(format!("{stem}.before-schema-{latest}.sqlite"));
        if dest.exists() {
            return Ok(Some(dest));
        }
        conn.execute("VACUUM INTO ?1", [dest.to_string_lossy().to_string()])?;
        Ok(Some(dest))
    }

    /// In-memory database (tests).
    pub fn open_in_memory() -> Result<Self> {
        Self::from_connection(Connection::open_in_memory()?)
    }

    fn from_connection(conn: Connection) -> Result<Self> {
        conn.execute_batch(
            "PRAGMA foreign_keys = ON;
             PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;",
        )?;
        let db = Db { conn: Mutex::new(conn), sync_quiet: std::sync::atomic::AtomicBool::new(false) };
        db.migrate()?;
        Ok(db)
    }

    pub fn conn(&self) -> MutexGuard<'_, Connection> {
        self.conn.lock().expect("db mutex poisoned")
    }

    fn migrate(&self) -> Result<()> {
        let mut conn = self.conn();
        let current: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        if current >= MIGRATIONS.len() as i64 {
            return Ok(());
        }
        // id rewrites need FK enforcement off; the pragma only takes effect outside a tx
        conn.pragma_update(None, "foreign_keys", false)?;
        let result = (|| -> Result<()> {
            for (i, (_name, sql)) in MIGRATIONS.iter().enumerate() {
                let version = (i + 1) as i64;
                if version <= current {
                    continue;
                }
                let tx = conn.transaction()?;
                tx.execute_batch(sql)?;
                data_migration(version, &tx)?;
                tx.pragma_update(None, "user_version", version)?;
                tx.commit()?;
            }
            Ok(())
        })();
        conn.pragma_update(None, "foreign_keys", true)?;
        result
    }

    pub fn schema_version(&self) -> Result<i64> {
        Ok(self.conn().query_row("PRAGMA user_version", [], |r| r.get(0))?)
    }

    pub fn get_setting(&self, key: &str) -> Result<Option<String>> {
        let conn = self.conn();
        let mut st = conn.prepare("SELECT value FROM setting WHERE key = ?1")?;
        let mut rows = st.query([key])?;
        Ok(match rows.next()? {
            Some(r) => r.get(0)?,
            None => None,
        })
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        self.conn().execute(
            "INSERT INTO setting(key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            [key, value],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrates_fresh_db() {
        let db = Db::open_in_memory().unwrap();
        assert_eq!(db.schema_version().unwrap(), MIGRATIONS.len() as i64);
        // idempotent
        db.migrate().unwrap();
        assert_eq!(db.schema_version().unwrap(), MIGRATIONS.len() as i64);
    }

    #[test]
    fn settings_roundtrip() {
        let db = Db::open_in_memory().unwrap();
        assert_eq!(db.get_setting("ui_lang").unwrap(), None);
        db.set_setting("ui_lang", "ja").unwrap();
        db.set_setting("ui_lang", "en").unwrap();
        assert_eq!(db.get_setting("ui_lang").unwrap().as_deref(), Some("en"));
    }
}
