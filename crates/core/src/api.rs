//! Data the app shows and sends back.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Sample {
    pub id: i64,
    /// Unix seconds.
    pub taken_at: i64,
    pub one: f64,
    pub five: f64,
    pub fifteen: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub sample_interval_secs: u64,
    pub retention_days: u32,
    pub launch_on_login: bool,
    pub start_minimized: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            sample_interval_secs: 5,
            retention_days: 7,
            launch_on_login: false,
            start_minimized: false,
        }
    }
}
