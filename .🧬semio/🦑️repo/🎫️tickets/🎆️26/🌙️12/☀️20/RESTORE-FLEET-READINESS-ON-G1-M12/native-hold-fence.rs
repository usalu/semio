//! 🛑 A publication fence kernel; its storage and exclusive-drain authority are supplied by the caller.

use std::io;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Marker { Missing, Held, Off, Invalid }

pub trait FenceStorage {
    fn latched(&self) -> io::Result<bool>;
    fn latch_durably(&mut self) -> io::Result<()>;
}

#[derive(Debug, Eq, PartialEq)]
pub enum Decision { Publish, Held, Acknowledged }

/// 🔐 Evaluates a marker at an already exclusively owned, drained publisher boundary.
pub fn at_drained_boundary(storage: &mut impl FenceStorage, marker: Marker) -> io::Result<Decision> {
    if storage.latched()? { return Ok(Decision::Held); }
    match marker {
        Marker::Missing | Marker::Off => Ok(Decision::Publish),
        Marker::Invalid => Ok(Decision::Held),
        Marker::Held => {
            storage.latch_durably()?;
            if !storage.latched()? { return Err(io::Error::other("publication fence latch did not persist")); }
            Ok(Decision::Acknowledged)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Store { latched: bool, fail_read: bool, fail_write: bool, lie_write: bool }

    impl FenceStorage for Store {
        fn latched(&self) -> io::Result<bool> {
            if self.fail_read { return Err(io::Error::other("read")); }
            Ok(self.latched)
        }
        fn latch_durably(&mut self) -> io::Result<()> {
            if self.fail_write { return Err(io::Error::other("write")); }
            if !self.lie_write { self.latched = true; }
            Ok(())
        }
    }

    #[test]
    fn held_marker_acknowledges_only_after_durable_latch_and_stays_held() {
        let mut disk = Store::default();
        assert_eq!(at_drained_boundary(&mut disk, Marker::Held).unwrap(), Decision::Acknowledged);
        assert_eq!(at_drained_boundary(&mut disk, Marker::Missing).unwrap(), Decision::Held);
        assert_eq!(at_drained_boundary(&mut disk, Marker::Off).unwrap(), Decision::Held);
        let mut restarted = Store { latched: disk.latched, ..Store::default() };
        assert_eq!(at_drained_boundary(&mut restarted, Marker::Missing).unwrap(), Decision::Held);
    }

    #[test]
    fn bad_or_unavailable_state_never_acknowledges_or_publishes() {
        let mut disk = Store::default();
        assert_eq!(at_drained_boundary(&mut disk, Marker::Invalid).unwrap(), Decision::Held);
        disk.fail_write = true;
        assert!(at_drained_boundary(&mut disk, Marker::Held).is_err());
        disk.fail_write = false;
        disk.lie_write = true;
        assert!(at_drained_boundary(&mut disk, Marker::Held).is_err());
        disk.fail_read = true;
        assert!(at_drained_boundary(&mut disk, Marker::Missing).is_err());
    }

    #[test]
    fn missing_and_off_are_open_only_without_a_durable_latch() {
        let mut disk = Store::default();
        assert_eq!(at_drained_boundary(&mut disk, Marker::Missing).unwrap(), Decision::Publish);
        assert_eq!(at_drained_boundary(&mut disk, Marker::Off).unwrap(), Decision::Publish);
    }
}
