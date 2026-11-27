use std::path::PathBuf;

use crate::{Error, Probe, Result};

/// Run-queue averages over 1, 5 and 15 minutes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LoadAvg {
    pub one: f64,
    pub five: f64,
    pub fifteen: f64,
}

/// Parses the first three fields of `/proc/loadavg`.
pub fn parse_loadavg(text: &str) -> Result<LoadAvg> {
    let malformed = || Error::Parse(text.trim().to_owned());
    let mut fields = text.split_ascii_whitespace().map(str::parse::<f64>);
    let mut next = || match fields.next() {
        Some(Ok(v)) if v.is_finite() && v >= 0.0 => Ok(v),
        _ => Err(malformed()),
    };
    Ok(LoadAvg {
        one: next()?,
        five: next()?,
        fifteen: next()?,
    })
}

pub struct ProcLoadAvg {
    path: PathBuf,
}

impl ProcLoadAvg {
    pub fn new() -> Self {
        Self::at("/proc/loadavg")
    }

    pub fn at(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }
}

impl Default for ProcLoadAvg {
    fn default() -> Self {
        Self::new()
    }
}

impl Probe for ProcLoadAvg {
    fn sample(&mut self) -> Result<LoadAvg> {
        let text = std::fs::read_to_string(&self.path).map_err(|source| Error::Read {
            path: self.path.display().to_string(),
            source,
        })?;
        parse_loadavg(&text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_proc_format() {
        let got = parse_loadavg("0.52 0.58 0.59 1/1234 5678\n").unwrap();
        assert_eq!(
            got,
            LoadAvg {
                one: 0.52,
                five: 0.58,
                fifteen: 0.59
            }
        );
    }

    #[test]
    fn rejects_short_or_bad_input() {
        for bad in ["", "0.1 0.2", "a b c", "-1 0 0", "NaN 0 0"] {
            assert!(parse_loadavg(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn reads_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("loadavg");
        std::fs::write(&path, "1.00 2.00 3.00 1/1 1\n").unwrap();
        assert_eq!(ProcLoadAvg::at(&path).sample().unwrap().fifteen, 3.0);
        assert!(
            ProcLoadAvg::at(dir.path().join("missing"))
                .sample()
                .is_err()
        );
    }
}
