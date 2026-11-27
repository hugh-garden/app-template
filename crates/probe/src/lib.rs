//! Domain logic kept free of Tauri so it builds and tests fast.

mod loadavg;

pub use loadavg::{LoadAvg, ProcLoadAvg, parse_loadavg};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("cannot read {path}: {source}")]
    Read {
        path: String,
        source: std::io::Error,
    },
    #[error("malformed loadavg: {0:?}")]
    Parse(String),
}

pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Seam the app polls; tests substitute scripted readings.
pub trait Probe {
    fn sample(&mut self) -> Result<LoadAvg>;
}
