use std::ops::RangeInclusive;
use std::time::Duration;

use crate::api::Settings;
use crate::error::{Error, Result};

const INTERVAL_SECS: RangeInclusive<u64> = 1..=3600;
const RETENTION_DAYS: RangeInclusive<u32> = 1..=365;
const DAY_SECS: i64 = 86_400;

impl Settings {
    /// Rejects out-of-range values before they reach the database.
    pub fn validated(self) -> Result<Self> {
        check(
            "sample interval",
            "seconds",
            &INTERVAL_SECS,
            self.sample_interval_secs,
        )?;
        check("retention", "days", &RETENTION_DAYS, self.retention_days)?;
        Ok(self)
    }

    pub fn sample_interval(&self) -> Duration {
        Duration::from_secs(
            self.sample_interval_secs
                .clamp(*INTERVAL_SECS.start(), *INTERVAL_SECS.end()),
        )
    }

    pub fn retention_secs(&self) -> i64 {
        i64::from(self.retention_days.max(1)) * DAY_SECS
    }
}

fn check<T: PartialOrd + Copy + std::fmt::Display>(
    what: &str,
    unit: &str,
    range: &RangeInclusive<T>,
    value: T,
) -> Result<()> {
    if range.contains(&value) {
        return Ok(());
    }
    Err(Error::Invalid(format!(
        "{what} must be {} to {} {unit}",
        range.start(),
        range.end()
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_valid() {
        assert!(Settings::default().validated().is_ok());
    }

    #[test]
    fn rejects_out_of_range() {
        let zero_interval = Settings {
            sample_interval_secs: 0,
            ..Settings::default()
        };
        let long_retention = Settings {
            retention_days: 366,
            ..Settings::default()
        };
        assert!(zero_interval.validated().is_err());
        assert!(long_retention.validated().is_err());
    }

    #[test]
    fn partial_json_uses_defaults() {
        let got: Settings = serde_json::from_str(r#"{"startMinimized":true}"#).unwrap();
        assert_eq!(
            got,
            Settings {
                start_minimized: true,
                ..Settings::default()
            }
        );
    }
}
