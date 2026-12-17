//! Stand-in of the real Puzzle3dPlaySnapshot root mount (same impls, same names replaced by Root).
use semio_s_artifact_puzzle_3d_mutations::{Puzzle3dMutation,Puzzle3dSnapshot};
use semio_s_artifact_puzzle_3d_diff::Puzzle3dDiff;
use semio_framework_value::DslValue;
use protocol::{Mutation,MutationDiff,DiffAlgebra};
use semio_os_kernel as protocol;
/// 🌱️ Immutable typed puzzle authority and its deferred first-party intrinsic view.
#[derive(Debug)]
pub struct Root {
    pub(crate) typed: std::sync::Arc<Puzzle3dSnapshot>,
    pub(crate) value: std::sync::OnceLock<std::sync::Arc<DslValue>>,
}

impl Root{
    /// 🎯️ Builds an immutable root from an admitted typed snapshot.
    pub fn new(typed: Puzzle3dSnapshot) -> Self {
        Self::from_typed(typed)
    }

    /// 🧬️ Retains typed mutation authority and defers its native host view.
    pub fn from_typed(typed: Puzzle3dSnapshot) -> Self {
        Self { typed: std::sync::Arc::new(typed), value: std::sync::OnceLock::new() }
    }

    /// 👁️ Materializes the first-party host view once per immutable root.
    pub fn value(&self) -> &DslValue {
        self.value.get_or_init(|| std::sync::Arc::new(semio_framework_value::ToValue::to_value(self.typed.as_ref()))).as_ref()
    }

    /// 🧬️ Borrows the immutable typed authority.
    pub fn typed(&self) -> &Puzzle3dSnapshot {
        self.typed.as_ref()
    }

    /// 🧬️ Shares the immutable typed authority — what a tool request holds without copying the document.
    pub fn typed_arc(&self) -> std::sync::Arc<Puzzle3dSnapshot> {
        std::sync::Arc::clone(&self.typed)
    }
}
impl Clone for Root {
    fn clone(&self) -> Self {
        let value = std::sync::OnceLock::new();
        if let Some(projected) = self.value.get() {
            let _ = value.set(std::sync::Arc::clone(projected));
        }
        Self { typed: std::sync::Arc::clone(&self.typed), value }
    }
}

impl PartialEq for Root {
    fn eq(&self, other: &Self) -> bool {
        self.typed == other.typed
    }
}

/// 🧒️ Composition view of the play snapshot: a puzzle document owns no child artifacts, so the
impl MutationDiff<Root> for Puzzle3dDiff {


}

impl DiffAlgebra<Root> for Puzzle3dDiff {

    fn is_empty(&self) -> bool {
        DiffAlgebra::<Puzzle3dSnapshot>::is_empty(self)
    }
}

impl Mutation<Root> for Puzzle3dMutation {
    type Diff = Puzzle3dDiff;

    /// 🧷️ Reuses the typed mutation metadata.
    const DESCRIPTORS: &'static [protocol::MutationLeafDescriptor] = <Self as Mutation<Puzzle3dSnapshot>>::DESCRIPTORS;
    const INPUT_SCHEMAS: &'static [&'static str] = <Self as Mutation<Puzzle3dSnapshot>>::INPUT_SCHEMAS;
    const INPUT_SCHEMA_DOCUMENTS: &'static [&'static [&'static str]] = <Self as Mutation<Puzzle3dSnapshot>>::INPUT_SCHEMA_DOCUMENTS;

    fn input_schema(&self) -> Option<&'static str> {
        Mutation::<Puzzle3dSnapshot>::input_schema(self)
    }

    fn payload_value(&self) -> DslValue {
        Mutation::<Puzzle3dSnapshot>::payload_value(self)
    }

    fn with_payload_value(&self, value: DslValue) -> Result<Self, semio_framework_value::ValueError> {
        Mutation::<Puzzle3dSnapshot>::with_payload_value(self, value)
    }

    fn descriptor(&self) -> &'static protocol::MutationLeafDescriptor {
        Mutation::<Puzzle3dSnapshot>::descriptor(self)
    }

    fn inverse_rows(&self) -> usize {
        Mutation::<Puzzle3dSnapshot>::inverse_rows(self)
    }




    fn may_emit_foreign_steps(&self) -> bool {
        Mutation::<Puzzle3dSnapshot>::may_emit_foreign_steps(self)
    }
    fn from_payload_value(kind: &str, value: DslValue) -> Result<Self, semio_framework_value::ValueError> {
        <Self as Mutation<Puzzle3dSnapshot>>::from_payload_value(kind, value)
    }
    fn conflict_target(&self) -> Vec<String> {
        Mutation::<Puzzle3dSnapshot>::conflict_target(self)
    }
}

/// 🪪️ `kinds`/`semantics`/`label`/`target` are projection-independent (the derive-generated
/// `SemanticMutation<Puzzle3dSnapshot>` impl above never actually reads `Puzzle3dSnapshot` data in
/// any of the four), so this bridges the same vocabulary onto `Root` by forwarding
/// straight through — the `SemanticMutation` twin of the `Mutation<Root>` bridge
/// immediately above, needed so `.editor_mutation_roster::<Puzzle3dPlayApp>()` can register this
/// dialect's real semantic vocabulary against the play app's own `Snapshot` type.
impl protocol::SemanticMutation<Root> for Puzzle3dMutation {
    fn kinds() -> &'static [protocol::SemanticDescriptor] {
        <Self as protocol::SemanticMutation<Puzzle3dSnapshot>>::kinds()
    }
    fn semantics(&self) -> &'static protocol::SemanticDescriptor {
        <Self as protocol::SemanticMutation<Puzzle3dSnapshot>>::semantics(self)
    }
    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        <Self as protocol::SemanticMutation<Puzzle3dSnapshot>>::label(self)
    }
    fn target(&self) -> Vec<String> {
        <Self as protocol::SemanticMutation<Puzzle3dSnapshot>>::target(self)
    }
}

/// ♻️ The typed authority retires through its own owner, then the deferred first-party host view, each as its own bounded cursor turn.
impl semio_framework_value::retirement::RetireOwned for Root {
    type RetirementCursor = semio_framework_value::retirement_fields_type!(semio_framework_value::retirement::arc_custody::ArcLease<Puzzle3dSnapshot>, Option<semio_framework_value::retirement::arc_custody::ArcLease<DslValue>>);
    fn retirement_seed(self) -> Self::RetirementCursor {
        let Self { typed, value } = self;
        semio_framework_value::retirement_fields_seed!(semio_framework_value::retirement::arc_custody::ArcLease::new(typed), value.into_inner().map(semio_framework_value::retirement::arc_custody::ArcLease::new))
    }

    fn retirement_birth_bytes(&self) -> Option<usize> {
        Some(std::mem::size_of::<Self::RetirementCursor>())
    }

    fn retirement_cold_bytes(&self) -> Option<usize> {
        let shared = |count: usize, weak: usize| weak == 0 && count > 1;
        let value_shared = self.value.get().is_none_or(|value| shared(std::sync::Arc::strong_count(value), std::sync::Arc::weak_count(value)));
        (shared(std::sync::Arc::strong_count(&self.typed), std::sync::Arc::weak_count(&self.typed)) && value_shared).then_some(0)
    }

    fn retirement_cold_release(self) -> Result<usize, Self> {
        if self.retirement_cold_bytes().is_none() { return Err(self); }
        drop(self);
        Ok(0)
    }

    fn controlled_retirement_supported() -> bool {
        true
    }
}

impl semio_framework_value::retained_clone::SharedTypedRoot for Root {
    type Typed = Puzzle3dSnapshot;
    fn typed(&self) -> &Puzzle3dSnapshot { Root::typed(self) }
    fn typed_mut(&mut self) -> Option<&mut Puzzle3dSnapshot> {
        if self.value.get().is_some() { return None; }
        std::sync::Arc::get_mut(&mut self.typed)
    }
    fn from_shared_typed(typed: std::sync::Arc<Puzzle3dSnapshot>) -> Self { Self { typed, value: std::sync::OnceLock::new() } }
    fn forget_derived(&mut self) { self.value = std::sync::OnceLock::new(); }
}
semio_framework_value::shared_typed_root_projection!(Root);
protocol::typed_root_retained!(Root; diff Puzzle3dDiff; mutation Puzzle3dMutation);

#[test]
fn the_shared_root_mounts_the_funded_mutation_preparation() {
    fn assert_retained<M: protocol::RetainedMutation<Root>, D: protocol::RetainedDiff<Root>>() {}
    assert_retained::<Puzzle3dMutation, Puzzle3dDiff>();
    let root = Root::new(Puzzle3dSnapshot::default());
    assert_eq!(std::mem::size_of_val(&root), std::mem::size_of::<Root>());
}
