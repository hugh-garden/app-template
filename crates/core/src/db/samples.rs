use probe::LoadAvg;
use rusqlite::Row;

use super::Db;
use crate::api::Sample;
use crate::error::{Error, Result};

const COLUMNS: &str = "id, taken_at, one, five, fifteen";

impl Db {
    pub fn insert_sample(&self, taken_at: i64, load: &LoadAvg) -> Result<Sample> {
        let sample = self.conn.query_row(
            &format!(
                "INSERT INTO samples (taken_at, one, five, fifteen) VALUES (?1, ?2, ?3, ?4)
                 RETURNING {COLUMNS}"
            ),
            (taken_at, load.one, load.five, load.fifteen),
            sample_from_row,
        )?;
        Ok(sample)
    }

    /// Newest first.
    pub fn recent_samples(&self, limit: u32) -> Result<Vec<Sample>> {
        let mut stmt = self.conn.prepare_cached(&format!(
            "SELECT {COLUMNS} FROM samples ORDER BY taken_at DESC, id DESC LIMIT ?1"
        ))?;
        let rows = stmt.query_map([limit], sample_from_row)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn latest_sample(&self) -> Result<Option<Sample>> {
        Ok(self.recent_samples(1)?.into_iter().next())
    }

    /// Oldest first, for export.
    pub fn all_samples(&self) -> Result<Vec<Sample>> {
        let mut stmt = self.conn.prepare_cached(&format!(
            "SELECT {COLUMNS} FROM samples ORDER BY taken_at, id"
        ))?;
        let rows = stmt.query_map([], sample_from_row)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Returns how many rows went.
    pub fn delete_samples_before(&self, cutoff: i64) -> Result<usize> {
        Ok(self
            .conn
            .execute("DELETE FROM samples WHERE taken_at < ?1", [cutoff])?)
    }

    pub fn clear_samples(&self) -> Result<usize> {
        Ok(self.conn.execute("DELETE FROM samples", [])?)
    }

    pub fn delete_sample(&self, id: i64) -> Result<()> {
        match self
            .conn
            .execute("DELETE FROM samples WHERE id = ?1", [id])?
        {
            0 => Err(Error::NotFound("sample")),
            _ => Ok(()),
        }
    }
}

fn sample_from_row(row: &Row) -> rusqlite::Result<Sample> {
    Ok(Sample {
        id: row.get(0)?,
        taken_at: row.get(1)?,
        one: row.get(2)?,
        five: row.get(3)?,
        fifteen: row.get(4)?,
    })
}
