//! Display text for loads, times and intervals.

use chrono::{Local, TimeZone};

pub fn load(value: f64) -> String {
    format!("{value:.2}")
}

pub fn time(secs: i64) -> String {
    Local
        .timestamp_opt(secs, 0)
        .single()
        .map_or_else(String::new, |t| t.format("%H:%M:%S").to_string())
}

pub fn interval(secs: u64) -> String {
    match secs {
        s if s < 60 => format!("{s}s"),
        s if s % 3600 == 0 => format!("{}h", s / 3600),
        s if s % 60 == 0 => format!("{}m", s / 60),
        s => format!("{}m {}s", s / 60, s % 60),
    }
}

pub fn plural(n: impl Into<u64>, one: &str, many: &str) -> String {
    let n = n.into();
    format!("{n} {}", if n == 1 { one } else { many })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intervals() {
        assert_eq!(interval(5), "5s");
        assert_eq!(interval(300), "5m");
        assert_eq!(interval(90), "1m 30s");
        assert_eq!(interval(3600), "1h");
    }

    #[test]
    fn loads() {
        assert_eq!(load(0.857), "0.86");
    }
}
