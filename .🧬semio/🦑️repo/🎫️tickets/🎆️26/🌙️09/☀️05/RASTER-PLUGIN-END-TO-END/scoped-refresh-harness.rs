extern crate self as semio_framework;
extern crate self as semio_plugin_ownership;

pub mod kernel {
    #[derive(Debug, PartialEq)]
    pub enum UiDirtyScope {
        Full,
        Partial { window_bodies: Vec<String>, panel_bodies: Vec<String>, utilities: bool, tools: bool, engagements: bool, measures: bool, labels: bool },
    }
    impl UiDirtyScope {
        pub fn wants_panel_body(&self, key: &str) -> bool {
            match self { Self::Full => true, Self::Partial { panel_bodies, .. } => panel_bodies.iter().any(|panel| panel == key) }
        }
    }
}
pub mod bounded_ownership {
    use std::collections::VecDeque;
    pub struct ArtifactFixedQueue<T> { pub items: VecDeque<T>, capacity: usize }
    impl<T> ArtifactFixedQueue<T> {
        pub fn new(capacity: usize) -> Self { Self { items: VecDeque::new(), capacity } }
        pub fn can_push(&self) -> bool { self.items.len() < self.capacity }
        pub fn push(&mut self, value: T) -> Result<(), T> { if !self.can_push() { return Err(value) } self.items.push_back(value); Ok(()) }
        pub fn pop(&mut self) -> Option<T> { self.items.pop_front() }
    }
}
#[path = "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🖼️render/📥️staging/🪟️projections/📌️scoped/🦀️.rs"]
mod scoped;

#[test]
fn shared_cases() {
    use bounded_ownership::ArtifactFixedQueue;
    use kernel::UiDirtyScope;
    let fixture = include_str!("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🖼️render/📥️staging/🪟️projections/🧪️tests/📌️scoped.csv");
    for line in fixture.lines().skip(1) {
        let row: Vec<_> = line.split(',').collect();
        let pending = (row[0] == "true").then_some("raster.play.layers");
        let acknowledgements = std::cell::Cell::new(0);
        let mut outbox = ArtifactFixedQueue::new(row[2].parse().unwrap());
        let panel = |key: &str| UiDirtyScope::Partial { window_bodies: Vec::new(), panel_bodies: vec![key.into()], utilities: false, tools: false, engagements: false, measures: false, labels: false };
        match row[3] { "panel" => outbox.push(panel("raster.play.layers")).unwrap(), "other" => outbox.push(panel("other")).unwrap(), "full" => outbox.push(UiDirtyScope::Full).unwrap(), "empty" => {}, _ => panic!("invalid fixture") }
        let admitted = scoped::admit_mounted_panel_refresh(pending, row[1] == "true", &mut outbox, |_| acknowledgements.set(acknowledgements.get() + 1));
        assert_eq!(admitted, row[4] == "true", "{line}");
        assert_eq!(acknowledgements.get(), usize::from(row[5] == "true"), "{line}");
        let output = match outbox.pop() { None => "empty", Some(UiDirtyScope::Full) => "full", Some(UiDirtyScope::Partial { panel_bodies, .. }) if panel_bodies == ["raster.play.layers"] => "panel", Some(UiDirtyScope::Partial { .. }) => "other" };
        assert_eq!(output, row[6], "{line}");
        assert!(outbox.pop().is_none(), "{line}");
    }
}
