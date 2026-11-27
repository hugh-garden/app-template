use rusqlite::Connection;

use crate::error::{Error, Result};

/// Index `i` migrates `user_version` from `i` to `i + 1`. Append only.
const MIGRATIONS: &[&str] = &[r"
    CREATE TABLE samples (
        id       INTEGER PRIMARY KEY,
        taken_at INTEGER NOT NULL,
        one      REAL NOT NULL CHECK (one >= 0),
        five     REAL NOT NULL CHECK (five >= 0),
        fifteen  REAL NOT NULL CHECK (fifteen >= 0)
    );

    CREATE INDEX samples_taken_at ON samples (taken_at);

    CREATE TABLE settings (
        key   TEXT PRIMARY KEY,
        value TEXT NOT NULL
    );
"];

pub fn run(conn: &mut Connection) -> Result<()> {
    let current: i64 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
    let known = MIGRATIONS.len();
    let applied = usize::try_from(current)
        .ok()
        .filter(|&v| v <= known)
        .ok_or_else(|| {
            Error::Invalid(format!(
                "database schema v{current} is newer than this app (v{known})"
            ))
        })?;
    for (version, sql) in (1i64..).zip(MIGRATIONS).skip(applied) {
        let tx = conn.transaction()?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", version)?;
        tx.commit()?;
        log::info!("migrated database to v{version}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrations_are_idempotent() -> Result<()> {
        let mut conn = Connection::open_in_memory()?;
        run(&mut conn)?;
        run(&mut conn)?;
        let version: i64 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
        assert_eq!(usize::try_from(version).ok(), Some(MIGRATIONS.len()));
        Ok(())
    }

    #[test]
    fn refuses_newer_schema() -> Result<()> {
        let mut conn = Connection::open_in_memory()?;
        conn.pragma_update(None, "user_version", 99)?;
        assert!(run(&mut conn).is_err());
        Ok(())
    }
}
