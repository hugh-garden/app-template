//! Example job: records system load and prunes old rows.

use std::time::Duration;

use probe::Probe;

use crate::api::{Sample, Settings};
use crate::db::SharedDb;
use crate::error::Result;
use crate::worker::Job;

const PRUNE_EVERY_SECS: i64 = 3600;

pub trait Listener {
    fn on_sample(&self, sample: &Sample);
}

pub struct Sampler<P, L> {
    db: SharedDb,
    probe: P,
    listener: L,
    settings: Settings,
    last_prune: Option<i64>,
}

impl<P: Probe, L: Listener> Sampler<P, L> {
    pub fn new(db: SharedDb, probe: P, listener: L, settings: Settings) -> Self {
        Self {
            db,
            probe,
            listener,
            settings,
            last_prune: None,
        }
    }

    fn tick_at(&mut self, now: i64) -> Result<Sample> {
        let load = self.probe.sample()?;
        let prune = self
            .last_prune
            .is_none_or(|last| now - last >= PRUNE_EVERY_SECS);
        let cutoff = now - self.settings.retention_secs();
        let sample = self.db.lock().transaction(|db| {
            if prune {
                let removed = db.delete_samples_before(cutoff)?;
                if removed > 0 {
                    log::info!("pruned {removed} old sample(s)");
                }
            }
            db.insert_sample(now, &load)
        })?;
        if prune {
            self.last_prune = Some(now);
        }
        self.listener.on_sample(&sample);
        Ok(sample)
    }
}

impl<P: Probe, L: Listener> Job for Sampler<P, L> {
    type Config = Settings;

    fn interval(&self) -> Duration {
        self.settings.sample_interval()
    }

    fn tick(&mut self) {
        if let Err(err) = self.tick_at(chrono::Utc::now().timestamp()) {
            log::warn!("sample failed: {err}");
        }
    }

    fn reconfigure(&mut self, settings: Settings) {
        self.settings = settings;
        self.last_prune = None;
        log::info!(
            "sampler reconfigured, every {}s",
            self.settings.sample_interval().as_secs()
        );
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use probe::LoadAvg;

    use super::*;
    use crate::db::Db;

    struct Scripted(Vec<probe::Result<LoadAvg>>);

    impl Probe for Scripted {
        fn sample(&mut self) -> probe::Result<LoadAvg> {
            self.0.remove(0)
        }
    }

    #[derive(Default)]
    struct Seen(RefCell<Vec<i64>>);

    impl Listener for &Seen {
        fn on_sample(&self, sample: &Sample) {
            self.0.borrow_mut().push(sample.taken_at);
        }
    }

    const LOAD: LoadAvg = LoadAvg {
        one: 1.0,
        five: 1.0,
        fifteen: 1.0,
    };

    #[test]
    fn records_notifies_and_prunes() {
        let db = SharedDb::new(Db::open_in_memory().unwrap());
        let seen = Seen::default();
        let day = Settings::default().retention_secs();
        let probe = Scripted(vec![
            Ok(LOAD),
            Err(probe::Error::Parse("x".into())),
            Ok(LOAD),
        ]);
        let mut sampler = Sampler::new(db.clone(), probe, &seen, Settings::default());

        sampler.tick_at(0).unwrap();
        assert!(sampler.tick_at(1).is_err(), "probe errors surface");
        assert_eq!(*seen.0.borrow(), [0]);

        sampler.tick_at(day + 1).unwrap();
        assert_eq!(*seen.0.borrow(), [0, day + 1]);
        let left: Vec<i64> = db
            .lock()
            .recent_samples(10)
            .unwrap()
            .iter()
            .map(|s| s.taken_at)
            .collect();
        assert_eq!(left, [day + 1], "sample older than retention pruned");
    }
}
