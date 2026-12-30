struct OpeningState { dropped_sources: std::collections::VecDeque<(std::path::PathBuf,(String,u32),String)> }
#[cfg(not(target_arch = "wasm32"))]
impl OpeningState {
    pub fn take_native_drop(&mut self, busy: bool) -> Option<(std::path::PathBuf, (String, u32), String)> {
        if busy { None } else { self.dropped_sources.pop_front() }
    }

    pub fn rebind_native_drops(&mut self, old: (&str, u32), new: (&str, u32)) {
        for (_, owner, _) in &mut self.dropped_sources {
            if owner.0 == old.0 && owner.1 == old.1 { *owner = (new.0.to_owned(), new.1); }
        }
    }
}

#[test]
fn fifo_waits_and_rebinds_exact_owner() {
 let mut shell = OpeningState { dropped_sources: std::collections::VecDeque::new() };
 shell.dropped_sources.push_back(("one".into(), ("p".into(),1), "c".into()));
 shell.dropped_sources.push_back(("two".into(), ("p".into(),1), "c".into()));
 shell.dropped_sources.push_back(("three".into(), ("q".into(),1), "c".into()));
 assert!(shell.take_native_drop(true).is_none());
 assert_eq!(shell.take_native_drop(false).unwrap().0, std::path::PathBuf::from("one"));
 assert!(shell.take_native_drop(true).is_none());
 shell.rebind_native_drops(("p",1),("p",2));
 assert_eq!(shell.take_native_drop(false).unwrap().1,("p".into(),2));
 assert_eq!(shell.take_native_drop(false).unwrap().1,("q".into(),1));
}
