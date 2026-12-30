//! 🧪️ Standalone control for actor-owned Find custody; not a runtime integration.

#[derive(Clone, Copy)]
struct DocumentIndexSource<'a> {
    instance: u32,
    document: &'a str,
    revision: [u8; 32],
}

#[derive(Debug, PartialEq, Eq)]
struct IndexKey {
    instance: u32,
    generation: u64,
    document: String,
    revision: [u8; 32],
    layers: String,
    layout: u8,
    pages: usize,
}

impl IndexKey {
    fn matches(&self, source: DocumentIndexSource<'_>, generation: u64, layers: &str, layout: u8, pages: usize) -> bool {
        self.instance == source.instance && self.generation == generation && self.document == source.document && self.revision == source.revision && self.layers == layers && self.layout == layout && self.pages == pages
    }
}

trait IndexRetirement {
    fn release_one(&mut self) -> bool;
}

struct Entry<I> {
    key: IndexKey,
    index: I,
}

struct FindIndexOwner<I> {
    instance: u32,
    generation: u64,
    active: Option<Entry<I>>,
    retiring: Option<Entry<I>>,
    closing: bool,
}

impl<I: IndexRetirement> FindIndexOwner<I> {
    fn new(instance: u32, generation: u64) -> Self {
        Self { instance, generation, active: None, retiring: None, closing: false }
    }

    fn install(&mut self, key: IndexKey, index: I) -> Result<(), (IndexKey, I)> {
        if self.closing || self.active.is_some() || self.retiring.is_some() || key.instance != self.instance || key.generation != self.generation {
            return Err((key, index));
        }
        self.active = Some(Entry { key, index });
        Ok(())
    }

    fn lease(&mut self, source: DocumentIndexSource<'_>, generation: u64, layers: &str, layout: u8, pages: usize) -> Option<&mut I> {
        if self.closing { return None; }
        self.active.as_mut().filter(|entry| entry.key.matches(source, generation, layers, layout, pages)).map(|entry| &mut entry.index)
    }

    fn retire_current(&mut self) -> bool {
        if self.retiring.is_some() { return false; }
        self.retiring = self.active.take();
        true
    }

    fn begin_close(&mut self) {
        self.closing = true;
        if self.retiring.is_none() { self.retiring = self.active.take(); }
    }

    fn retirement_step(&mut self, granted: bool) -> bool {
        if !granted { return false; }
        let Some(entry) = self.retiring.as_mut() else { return true; };
        if entry.index.release_one() { self.retiring = None; }
        self.retiring.is_none()
    }

    fn terminal_is_empty(&self) -> bool {
        self.closing && self.active.is_none() && self.retiring.is_none()
    }
}

#[cfg(feature = "semio")]
fn with_find_index_session<T: semio_framework_value::retirement::RetireOwned, R>(
    owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
    access: &mut semio_plugin::ArtifactInferenceSessionAccess<T>,
    cx: &mut semio_plugin::StepContext<'_>,
    init: impl FnOnce(&mut semio_plugin::StepContext<'_>) -> Result<Option<T>, semio_framework_job::OriginalTurnFailure>,
    apply: impl FnOnce(&mut T, &mut semio_plugin::StepContext<'_>) -> R,
) -> Result<Option<R>, semio_framework_job::OriginalTurnFailure> {
    owner.with_inference_session("pdf.find-index", access, cx, init, apply)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug)]
    struct FakeIndex { cursor: u64, remaining: usize }

    impl IndexRetirement for FakeIndex {
        fn release_one(&mut self) -> bool {
            self.remaining = self.remaining.saturating_sub(1);
            self.remaining == 0
        }
    }

    fn source(instance: u32, revision: u8) -> DocumentIndexSource<'static> {
        let mut bytes = [0; 32];
        bytes[31] = revision;
        DocumentIndexSource { instance, document: "document", revision: bytes }
    }

    fn key(instance: u32, generation: u64, revision: u8) -> IndexKey {
        let source = source(instance, revision);
        IndexKey { instance, generation, document: source.document.into(), revision: source.revision, layers: "layers".into(), layout: 1, pages: 96 }
    }

    fn lease(owner: &mut FindIndexOwner<FakeIndex>, instance: u32, generation: u64, revision: u8) -> Option<&mut FakeIndex> {
        owner.lease(source(instance, revision), generation, "layers", 1, 96)
    }

    #[test]
    fn concurrent_actors_never_evict_each_other() {
        let mut owners: Vec<_> = (0..40).map(|id| {
            let mut owner = FindIndexOwner::new(id, 1);
            owner.install(key(id, 1, 1), FakeIndex { cursor: u64::from(id) + 1, remaining: 2 }).unwrap();
            owner
        }).collect();
        for (id, owner) in owners.iter_mut().enumerate() {
            assert_eq!(lease(owner, id as u32, 1, 1).unwrap().cursor, id as u64 + 1);
            assert!(lease(owner, id as u32, 1, 2).is_none());
            assert!(lease(owner, id as u32, 2, 1).is_none());
        }
    }

    #[test]
    fn exact_identity_and_view_context_are_required() {
        let mut owner = FindIndexOwner::new(1, 3);
        owner.install(key(1, 3, 1), FakeIndex { cursor: 9, remaining: 2 }).unwrap();
        assert!(lease(&mut owner, 2, 3, 1).is_none());
        assert!(owner.lease(DocumentIndexSource { document: "other", ..source(1, 1) }, 3, "layers", 1, 96).is_none());
        assert!(owner.lease(source(1, 1), 3, "other", 1, 96).is_none());
        assert!(owner.lease(source(1, 1), 3, "layers", 2, 96).is_none());
        assert!(owner.lease(source(1, 1), 3, "layers", 1, 97).is_none());
        assert_eq!(lease(&mut owner, 1, 3, 1).unwrap().cursor, 9);
    }

    #[test]
    fn replacement_waits_for_granted_retirement() {
        let mut owner = FindIndexOwner::new(1, 3);
        owner.install(key(1, 3, 1), FakeIndex { cursor: 9, remaining: 2 }).unwrap();
        assert!(owner.retire_current());
        assert!(owner.install(key(1, 3, 2), FakeIndex { cursor: 10, remaining: 1 }).is_err());
        assert!(!owner.retirement_step(false));
        assert!(!owner.retirement_step(true));
        assert!(owner.retirement_step(true));
        owner.install(key(1, 3, 2), FakeIndex { cursor: 10, remaining: 1 }).unwrap();
        assert!(lease(&mut owner, 1, 3, 1).is_none());
        assert_eq!(lease(&mut owner, 1, 3, 2).unwrap().cursor, 10);
    }

    #[test]
    fn close_revokes_leases_and_reopen_has_new_generation() {
        let mut old = FindIndexOwner::new(1, 3);
        old.install(key(1, 3, 1), FakeIndex { cursor: 9, remaining: 2 }).unwrap();
        old.begin_close();
        assert!(lease(&mut old, 1, 3, 1).is_none());
        assert!(!old.terminal_is_empty());
        assert!(!old.retirement_step(true));
        assert!(old.retirement_step(true));
        assert!(old.terminal_is_empty());
        let mut reopened = FindIndexOwner::new(1, 4);
        reopened.install(key(1, 4, 1), FakeIndex { cursor: 10, remaining: 1 }).unwrap();
        assert!(lease(&mut reopened, 1, 3, 1).is_none());
        assert_eq!(lease(&mut reopened, 1, 4, 1).unwrap().cursor, 10);
    }
}
