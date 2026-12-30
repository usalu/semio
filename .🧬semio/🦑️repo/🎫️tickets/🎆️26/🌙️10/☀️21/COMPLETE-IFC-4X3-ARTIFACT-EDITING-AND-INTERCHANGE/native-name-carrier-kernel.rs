//! 🧷 Borrowed identity kernel for a future committed selected-entity carrier.
pub struct Carrier<'a, T> {
    source: Option<&'a T>,
    revision: [u8; 32],
    instance: u32,
    entity: u64,
}
impl<'a, T> Carrier<'a, T> {
    pub fn capture(source: &'a T, revision: [u8; 32], instance: u32, entity: u64) -> Option<Self> {
        (entity != 0).then_some(Self { source: Some(source), revision, instance, entity })
    }
    pub fn matches(&self, source: &T, revision: [u8; 32], instance: u32, entity: u64, cancelled: bool) -> bool {
        !cancelled && self.source.is_some_and(|original| std::ptr::eq(original, source)) &&
            self.revision == revision && self.instance == instance && self.entity == entity
    }
    pub fn retire(&mut self) { self.source = None; }
}
