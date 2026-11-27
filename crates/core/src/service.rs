//! Everything the app does with its data, in one place.

use std::fs::File;
use std::io::BufWriter;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use probe::ProcLoadAvg;

use crate::api::{Sample, Settings};
use crate::db::{Db, SharedDb};
use crate::error::{Error, Result};
use crate::export;
use crate::sampler::{Listener, Sampler};
use crate::worker::WorkerHandle;

const APP_ID: &str = "dev.apptemplate.app";
const DB_FILE: &str = "app.db";
const MAX_LIST: u32 = 1000;

/// `$XDG_DATA_HOME`, else `~/.local/share`.
fn data_home() -> Result<PathBuf> {
    if let Some(dir) = std::env::var_os("XDG_DATA_HOME").filter(|d| !d.is_empty()) {
        return Ok(PathBuf::from(dir));
    }
    std::env::var_os("HOME")
        .map(|h| Path::new(&h).join(".local/share"))
        .ok_or_else(|| Error::Invalid("HOME isn't set".into()))
}

struct Notify<F>(F);

impl<F: Fn(&Sample)> Listener for Notify<F> {
    fn on_sample(&self, sample: &Sample) {
        (self.0)(sample);
    }
}

/// Cheap to clone; every clone shares one database and one sampler.
#[derive(Clone)]
pub struct Service {
    db: SharedDb,
    sampler: Arc<WorkerHandle<Settings>>,
}

impl Service {
    /// Opens the database and starts sampling. `on_sample` runs on the
    /// sampler thread after each sample is saved.
    pub fn start(on_sample: impl Fn(&Sample) + Send + 'static) -> Result<Self> {
        let dir = data_home()?.join(APP_ID);
        std::fs::create_dir_all(&dir)?;
        let db = SharedDb::new(Db::open(&dir.join(DB_FILE))?);
        let settings = db.lock().load_settings()?;
        let worker_db = db.clone();
        let sampler = WorkerHandle::spawn("sampler", move || {
            Sampler::new(worker_db, ProcLoadAvg::new(), Notify(on_sample), settings)
        })?;
        Ok(Self {
            db,
            sampler: Arc::new(sampler),
        })
    }

    /// Stops the sampler thread; call once on quit.
    pub fn shutdown(&self) {
        self.sampler.shutdown();
    }

    pub fn recent_samples(&self, limit: u32) -> Result<Vec<Sample>> {
        self.db.lock().recent_samples(limit.clamp(1, MAX_LIST))
    }

    pub fn latest_sample(&self) -> Result<Option<Sample>> {
        self.db.lock().latest_sample()
    }

    pub fn delete_sample(&self, id: i64) -> Result<()> {
        self.db.lock().delete_sample(id)
    }

    /// Returns how many samples were deleted.
    pub fn clear_samples(&self) -> Result<usize> {
        self.db.lock().clear_samples()
    }

    /// Times in the local zone.
    pub fn export_csv(&self, path: &Path) -> Result<()> {
        let samples = self.db.lock().all_samples()?;
        export::write_csv(
            BufWriter::new(File::create(path)?),
            &chrono::Local,
            &samples,
        )
    }

    pub fn settings(&self) -> Result<Settings> {
        self.db.lock().load_settings()
    }

    /// Launch on login is the app's job; see `app/src/autostart.rs`.
    pub fn save_settings(&self, settings: Settings) -> Result<Settings> {
        let settings = settings.validated()?;
        self.db.lock().save_settings(&settings)?;
        self.sampler.reconfigure(settings.clone());
        Ok(settings)
    }
}
