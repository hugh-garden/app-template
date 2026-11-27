use probe::LoadAvg;

use super::Db;
use crate::api::Settings;
use crate::error::Error;

const LOAD: LoadAvg = LoadAvg {
    one: 0.5,
    five: 0.25,
    fifteen: 0.125,
};

#[test]
fn insert_returns_stored_row() {
    let db = Db::open_in_memory().unwrap();
    let sample = db.insert_sample(100, &LOAD).unwrap();
    assert_eq!(db.latest_sample().unwrap(), Some(sample.clone()));
    assert_eq!(
        (sample.taken_at, sample.one, sample.fifteen),
        (100, 0.5, 0.125)
    );
}

#[test]
fn recent_is_newest_first_and_limited() {
    let db = Db::open_in_memory().unwrap();
    for t in [10, 30, 20] {
        db.insert_sample(t, &LOAD).unwrap();
    }
    let times = |limit| -> Vec<i64> {
        db.recent_samples(limit)
            .unwrap()
            .iter()
            .map(|s| s.taken_at)
            .collect()
    };
    assert_eq!(times(10), [30, 20, 10]);
    assert_eq!(times(2), [30, 20]);
    assert_eq!(db.latest_sample().unwrap().map(|s| s.taken_at), Some(30));
    let all: Vec<i64> = db
        .all_samples()
        .unwrap()
        .iter()
        .map(|s| s.taken_at)
        .collect();
    assert_eq!(all, [10, 20, 30]);
}

#[test]
fn prune_keeps_cutoff_and_later() {
    let db = Db::open_in_memory().unwrap();
    for t in [10, 20, 30] {
        db.insert_sample(t, &LOAD).unwrap();
    }
    assert_eq!(db.delete_samples_before(20).unwrap(), 1);
    assert_eq!(db.recent_samples(10).unwrap().len(), 2);
    assert_eq!(db.clear_samples().unwrap(), 2);
    assert_eq!(db.latest_sample().unwrap(), None);
}

#[test]
fn rejects_negative_load() {
    let db = Db::open_in_memory().unwrap();
    let bad = LoadAvg { one: -1.0, ..LOAD };
    assert!(matches!(db.insert_sample(1, &bad), Err(Error::Db(_))));
}

#[test]
fn transaction_rolls_back_on_error() {
    let mut db = Db::open_in_memory().unwrap();
    let result: crate::error::Result<()> = db.transaction(|db| {
        db.insert_sample(1, &LOAD)?;
        Err(Error::Invalid("abort".into()))
    });
    assert!(result.is_err());
    assert_eq!(db.latest_sample().unwrap(), None);
}

#[test]
fn settings_roundtrip() {
    let db = Db::open_in_memory().unwrap();
    assert_eq!(db.load_settings().unwrap(), Settings::default());
    let custom = Settings {
        sample_interval_secs: 30,
        ..Settings::default()
    };
    db.save_settings(&custom).unwrap();
    db.save_settings(&custom).unwrap();
    assert_eq!(db.load_settings().unwrap(), custom);
}

#[test]
fn delete_missing_is_not_found() {
    let db = Db::open_in_memory().unwrap();
    let id = db.insert_sample(1, &LOAD).unwrap().id;
    db.delete_sample(id).unwrap();
    assert!(matches!(db.delete_sample(id), Err(Error::NotFound(_))));
}
