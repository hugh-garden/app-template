use rusqlite::OptionalExtension;

use super::Db;
use crate::api::Settings;
use crate::error::Result;

const KEY: &str = "app";

impl Db {
    /// Missing or partial JSON falls back to defaults per field.
    pub fn load_settings(&self) -> Result<Settings> {
        let raw: Option<String> = self
            .conn
            .query_row("SELECT value FROM settings WHERE key = ?1", [KEY], |row| {
                row.get(0)
            })
            .optional()?;
        match raw {
            Some(json) => Ok(serde_json::from_str(&json)?),
            None => Ok(Settings::default()),
        }
    }

    pub fn save_settings(&self, settings: &Settings) -> Result<()> {
        self.conn.execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2)
             ON CONFLICT (key) DO UPDATE SET value = excluded.value",
            (KEY, serde_json::to_string(settings)?),
        )?;
        Ok(())
    }
}
