//! Prints one reading: `cargo run -p probe --example sample`.

use probe::{Probe, ProcLoadAvg};

fn main() -> probe::Result<()> {
    let load = ProcLoadAvg::new().sample()?;
    println!("{:.2} {:.2} {:.2}", load.one, load.five, load.fifteen);
    Ok(())
}
