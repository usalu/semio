//! 🧪 Shim-only experiment for ownership, quoted allocation and authority handoff.
use std::sync::{Arc, Weak};

struct Snapshot(Vec<&'static str>);
struct Command { sheet: String, formula: String }
struct Authority { owner: Weak<Snapshot>, index: usize }
struct Preview { owner: Arc<Snapshot>, index: usize, formula: String }
struct Lookup {
    owner: Arc<Snapshot>, command: Command, index: usize, scratch: Vec<u8>,
    authority: Option<Authority>, closing: bool,
}
impl Lookup {
    fn new(owner: Arc<Snapshot>, command: Command) -> Self {
        Self { owner, command, index: 0, scratch: Vec::new(), authority: None, closing: false }
    }
    fn step(&mut self, work: usize, capacity: usize) -> Result<bool, &'static str> {
        if self.closing { return Err("closed"); }
        if self.authority.is_some() { return Ok(true); }
        if self.scratch.capacity() == 0 {
            if capacity >= 1 { self.scratch.reserve_exact(1); }
            return Ok(false);
        }
        if work == 0 { return Ok(false); }
        let part = self.owner.0.get(self.index).ok_or("missing worksheet")?;
        if *part == self.command.sheet {
            self.authority = Some(Authority { owner: Arc::downgrade(&self.owner), index: self.index });
        }
        self.index += 1;
        Ok(self.authority.is_some())
    }
    fn begin_close(&mut self) { self.closing = true; }
    fn close_step(&mut self, release: usize) -> bool {
        assert!(self.closing);
        if self.scratch.capacity() <= release { self.scratch = Vec::new(); }
        self.scratch.capacity() == 0
    }
    fn into_preview(self) -> Result<Preview, &'static str> {
        if !self.closing || self.scratch.capacity() != 0 { return Err("storage retained"); }
        let authority = self.authority.ok_or("no authority")?;
        if !Weak::ptr_eq(&authority.owner, &Arc::downgrade(&self.owner)) { return Err("different snapshot"); }
        Ok(Preview { owner: self.owner, index: authority.index, formula: self.command.formula })
    }
}

#[test]
fn grants_handoff_and_cancel() {
    let owner = Arc::new(Snapshot(vec!["workbook", "other", "Sheet1"]));
    let mut work = Lookup::new(owner.clone(), Command { sheet: "Sheet1".into(), formula: "SUM(A1)".into() });
    assert!(!work.step(1, 0).unwrap());
    assert!(!work.step(1, 1).unwrap());
    assert!(!work.step(1, 1).unwrap());
    assert!(!work.step(1, 1).unwrap());
    assert!(work.step(1, 1).unwrap());
    work.begin_close();
    assert!(!work.close_step(0));
    assert!(work.close_step(1));
    let preview = work.into_preview().ok().unwrap();
    assert!(Arc::ptr_eq(&preview.owner, &owner));
    assert_eq!((preview.index, preview.formula.as_str()), (2, "SUM(A1)"));
    let weak = Arc::downgrade(&owner);
    let mut cancelled = Lookup::new(owner, Command { sheet: "Sheet1".into(), formula: "x".into() });
    cancelled.step(1, 1).unwrap();
    cancelled.begin_close();
    assert!(cancelled.step(1, 1).is_err());
    assert!(!cancelled.close_step(0));
    assert!(cancelled.close_step(1));
    assert!(cancelled.into_preview().is_err());
    drop(preview);
    assert!(weak.upgrade().is_none());
}
