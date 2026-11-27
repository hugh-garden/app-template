use std::fmt::Display;
use std::io::Write;

use chrono::{SecondsFormat, TimeZone};

use crate::api::Sample;
use crate::error::Result;

pub fn write_csv<Tz, W>(out: W, tz: &Tz, samples: &[Sample]) -> Result<()>
where
    Tz: TimeZone,
    Tz::Offset: Display,
    W: Write,
{
    let mut writer = csv::Writer::from_writer(out);
    writer.write_record(["taken_at", "one", "five", "fifteen"])?;
    for s in samples {
        writer.write_record([
            iso(tz, s.taken_at),
            s.one.to_string(),
            s.five.to_string(),
            s.fifteen.to_string(),
        ])?;
    }
    writer.flush()?;
    Ok(())
}

fn iso<Tz: TimeZone>(tz: &Tz, ts: i64) -> String
where
    Tz::Offset: Display,
{
    tz.timestamp_opt(ts, 0)
        .single()
        .map_or_else(String::new, |dt| {
            dt.to_rfc3339_opts(SecondsFormat::Secs, false)
        })
}

#[cfg(test)]
mod tests {
    use chrono::FixedOffset;

    use super::*;

    #[test]
    fn writes_local_iso_rows() {
        let samples = [Sample {
            id: 1,
            taken_at: 0,
            one: 0.5,
            five: 1.0,
            fifteen: 2.25,
        }];
        let mut out = Vec::new();
        write_csv(&mut out, &FixedOffset::east_opt(3600).unwrap(), &samples).unwrap();
        assert_eq!(
            String::from_utf8(out).unwrap(),
            "taken_at,one,five,fifteen\n1970-01-01T01:00:00+01:00,0.5,1,2.25\n"
        );
    }
}
