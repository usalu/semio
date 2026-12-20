//! 🌱️ Play snapshot authority and codecs: the immutable typed puzzle authority with its host view, mutation and diff algebra, retirement and the dsl, pack and sqlite codecs. See [`super`].

use super::*;

//#region 🔖️PlaySnapshot
/// 🌱️ Immutable typed puzzle authority and its deferred first-party intrinsic view.
#[derive(Debug)]
pub struct Puzzle3dPlaySnapshot {
    pub(super) typed: std::sync::Arc<Puzzle3dSnapshot>,
    pub(super) value: std::sync::OnceLock<std::sync::Arc<DslValue>>,
}

impl Puzzle3dPlaySnapshot {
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

/// 🌱️ Encodes the admitted typed authority through the native value port.
impl semio_framework_value::ToValue for Puzzle3dPlaySnapshot {
    fn to_value(&self) -> DslValue { <Puzzle3dSnapshot as semio_framework_value::ToValue>::to_value(self.typed()) }
    fn to_value_controlled(&self, control: &mut semio_framework_value::NativeEncodeControl<'_>) -> Result<DslValue, semio_framework_value::ValueError> { <Puzzle3dSnapshot as semio_framework_value::ToValue>::to_value_controlled(self.typed(), control) }
}

impl semio_framework_value::FromValue for Puzzle3dPlaySnapshot {
    fn from_value(value: DslValue) -> Result<Self, semio_framework_value::ValueError> { <Puzzle3dSnapshot as semio_framework_value::FromValue>::from_value(value).map(Self::from_typed) }
    fn from_value_controlled(value: &DslValue, control: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>) -> Result<Self, semio_framework_value::ValueError> { <Puzzle3dSnapshot as semio_framework_value::FromValue>::from_value_controlled(value, control).map(Self::from_typed) }
}

impl Clone for Puzzle3dPlaySnapshot {
    fn clone(&self) -> Self {
        let value = std::sync::OnceLock::new();
        if let Some(projected) = self.value.get() {
            let _ = value.set(std::sync::Arc::clone(projected));
        }
        Self { typed: std::sync::Arc::clone(&self.typed), value }
    }
}

impl PartialEq for Puzzle3dPlaySnapshot {
    fn eq(&self, other: &Self) -> bool {
        self.typed == other.typed
    }
}

/// 🧒️ Composition view of the play snapshot: a puzzle document owns no child artifacts, so the
/// typed snapshot's own (empty) composition is the whole answer.
impl semio_framework_schema_composition::ArtifactCompositionFields for Puzzle3dPlaySnapshot {
    fn visit_child_refs<'a, V: semio_framework_schema_composition::ChildRefVisitor<'a>>(&'a self, visitor: &mut V) -> Result<(), V::Error> {
        semio_framework_schema_composition::ArtifactCompositionFields::visit_child_refs(self.typed.as_ref(), visitor)
    }
    fn child_slots() -> &'static [semio_framework_schema_composition::ChildSlotSpec] {
        <Puzzle3dSnapshot as semio_framework_schema_composition::ArtifactCompositionFields>::child_slots()
    }
    fn link_slots() -> &'static [semio_framework_schema_composition::LinkSlotSpec] {
        <Puzzle3dSnapshot as semio_framework_schema_composition::ArtifactCompositionFields>::link_slots()
    }
}

impl MutationDiff<Puzzle3dPlaySnapshot> for Puzzle3dDiff {


}

impl DiffAlgebra<Puzzle3dPlaySnapshot> for Puzzle3dDiff {

    fn is_empty(&self) -> bool {
        DiffAlgebra::<Puzzle3dSnapshot>::is_empty(self)
    }
}

impl Mutation<Puzzle3dPlaySnapshot> for Puzzle3dMutation {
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
/// any of the four), so this bridges the same vocabulary onto `Puzzle3dPlaySnapshot` by forwarding
/// straight through — the `SemanticMutation` twin of the `Mutation<Puzzle3dPlaySnapshot>` bridge
/// immediately above, needed so `.editor_mutation_roster::<Puzzle3dPlayApp>()` can register this
/// dialect's real semantic vocabulary against the play app's own `Snapshot` type.
impl protocol::SemanticMutation<Puzzle3dPlaySnapshot> for Puzzle3dMutation {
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
/// 🔗️ The play root shares one typed authority and caches its host view, so it clones deep through the shared-root cursor and mounts the funded mutation and diff owners of the typed record.
impl semio_framework_value::retained_clone::SharedTypedRoot for Puzzle3dPlaySnapshot {
    type Typed = Puzzle3dSnapshot;
    fn typed(&self) -> &Puzzle3dSnapshot { Puzzle3dPlaySnapshot::typed(self) }
    fn typed_mut(&mut self) -> Option<&mut Puzzle3dSnapshot> {
        if self.value.get().is_some() { return None; }
        std::sync::Arc::get_mut(&mut self.typed)
    }
    fn from_shared_typed(typed: std::sync::Arc<Puzzle3dSnapshot>) -> Self { Self { typed, value: std::sync::OnceLock::new() } }
    fn forget_derived(&mut self) { self.value = std::sync::OnceLock::new(); }
}
semio_framework_value::shared_typed_root_projection!(Puzzle3dPlaySnapshot);
protocol::typed_root_retained!(Puzzle3dPlaySnapshot; diff Puzzle3dDiff; mutation Puzzle3dMutation);
//#endregion 🔖️PlaySnapshot

/// ♻️ The typed authority retires through its own owner, then the deferred first-party host view, each as its own bounded cursor turn.
impl semio_framework_value::retirement::RetireOwned for Puzzle3dPlaySnapshot {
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

//#region 🚪️Codecs
impl pack::snapshot::ArtifactDsl for Puzzle3dPlaySnapshot {
    const EXTENSION: &'static str = "puzzle3d-play";

    fn envelope_id() -> &'static str { <Puzzle3dSnapshot as pack::snapshot::ArtifactDsl>::envelope_id() }
    fn parse_dsl(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> { <Puzzle3dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text).map(Self::from_typed) }
    fn print_dsl(&self) -> String { <Puzzle3dSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(self.typed()) }
}

/// 📦️ Packs through the typed authority, so the play kind shares `Puzzle3dSnapshot`'s derived record
/// layout and pack-schema identity.
impl pack::snapshot::ArtifactPack for Puzzle3dPlaySnapshot {
    
    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        self.typed().encode_pack_with(options)
    }

    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        <Puzzle3dSnapshot as pack::snapshot::ArtifactPack>::decode_pack_with(bytes, options).map(Self::from_typed)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> { Self::decode_pack_from_source_owned(source, options) }

    fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> {
        <Puzzle3dSnapshot as pack::snapshot::ArtifactPack>::record_spec()
    }
}

impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for Puzzle3dPlaySnapshot {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}

fn sqlite_snapshot_codec() -> Option<store::os_store::serialization::ArtifactSqliteSnapshotCodec> {Some(<Self as store::os_store::ArtifactSqliteSnapshotOperations>::sqlite_codec())}
}

impl ArtifactSqliteSnapshotHost for Puzzle3dPlaySnapshot {
    
    
    
    fn decode_sqlite_snapshot_native(payload: &store::io_schema::IoPayload, c: &mut SqliteSnapshotControl<'_>,native_control:&mut semio_os_kernel::NativeSnapshotDecodeOwner<'_, '_>,output:&mut Option<store::os_store::serialization::SnapshotReceivingOutput<Self>>)->store::os_store::serialization::SnapshotReceivingOutcome {
        if output.is_some(){return semio_framework_value::RetainedWorkOutcome{result:Err(store::sqlite_snapshot::SqliteStageFailure::NotStarted(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"original snapshot output slot is occupied"))),work:0}}
        let mut typed=None;let outcome=Puzzle3dSnapshot::decode_sqlite_snapshot_native(payload,c,native_control,&mut typed);
        *output=typed.map(|result|result.map(Self::from_typed).map_err(|failure|failure.map_operation(Self::from_typed)));outcome
    }
    fn encode_sqlite_snapshot_native(&self, encoding: SnapshotEncoding, c: &mut SqliteSnapshotControl<'_>,native_owner:&mut semio_os_kernel::NativeSnapshotEncodeOwner<'_, '_>,output:&mut Option<store::os_store::serialization::SnapshotReceivingOutput<store::io_schema::IoPayload>>)->store::os_store::serialization::SnapshotReceivingOutcome {
        self.typed().encode_sqlite_snapshot_native(encoding, c,native_owner,output)
    }
    fn validate_sqlite_snapshot_subset(&self, dialect: &semio_framework_artifact_reference::ArtifactDialect, d: &SqliteDatabase, c: &mut SqliteSnapshotControl<'_>) -> store::io_schema::IoResult<()> {
        self.typed().validate_sqlite_snapshot_subset(dialect, d, c)
    }
}

impl pack::snapshot::ArtifactSqliteSnapshot for Puzzle3dPlaySnapshot {
const SQLITE_SCHEMA: &'static str = Puzzle3dSnapshot::SQLITE_SCHEMA;
fn to_sqlite_database(&self, c: &mut SqliteSnapshotControl<'_>) -> Result<SqliteDatabase, ValueError> {
        self.typed().to_sqlite_database(c)
    }
fn from_sqlite_database(d: &SqliteDatabase, c: &mut SqliteSnapshotControl<'_>) -> Result<Self, ValueError> {
        Puzzle3dSnapshot::from_sqlite_database(d, c).map(Self::from_typed)
    }
}
//#endregion 🚪️Codecs

//#region 🧪️TestSerde
#[cfg(test)]
impl serde::Serialize for Puzzle3dPlaySnapshot {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serde::Serialize::serialize(self.typed(), serializer)
    }
}

#[cfg(test)]
impl<'de> serde::Deserialize<'de> for Puzzle3dPlaySnapshot {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        <Puzzle3dSnapshot as serde::Deserialize>::deserialize(deserializer).map(Self::new)
    }
}
//#endregion 🧪️TestSerde

#[cfg(test)]
#[path = "🧪️shared-root.rs"]
mod shared_root_tests;
