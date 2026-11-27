//! −/+ move through presets instead of counting by one.

pub const INTERVAL_SECS: [u64; 9] = [1, 2, 5, 10, 30, 60, 300, 900, 3600];
pub const RETENTION_DAYS: [u32; 8] = [1, 3, 7, 14, 30, 90, 180, 365];

/// The next preset above or below `value`; stays put at either end.
pub fn step<T: Copy + PartialOrd>(presets: &[T], value: T, up: bool) -> T {
    let next = if up {
        presets.iter().find(|&&p| p > value)
    } else {
        presets.iter().rev().find(|&&p| p < value)
    };
    next.copied().unwrap_or(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moves_to_neighbouring_preset() {
        assert_eq!(step(&INTERVAL_SECS, 5, true), 10);
        assert_eq!(step(&INTERVAL_SECS, 5, false), 2);
        // off-preset values snap to the next one
        assert_eq!(step(&INTERVAL_SECS, 7, true), 10);
        assert_eq!(step(&INTERVAL_SECS, 7, false), 5);
    }

    #[test]
    fn stays_at_the_ends() {
        assert_eq!(step(&RETENTION_DAYS, 365, true), 365);
        assert_eq!(step(&RETENTION_DAYS, 1, false), 1);
    }
}
