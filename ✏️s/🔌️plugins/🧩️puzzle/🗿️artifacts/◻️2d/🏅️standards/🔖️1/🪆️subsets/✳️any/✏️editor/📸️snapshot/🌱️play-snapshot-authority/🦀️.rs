//! 🌱️ Play snapshot authority: the immutable typed puzzle authority with its host view, mutation and diff algebra, retirement and the pack, dsl and sqlite codecs. See [`super`].

use super::*;

//#region 🔖️PlaySnapshot
/// 🌱️ Immutable typed puzzle authority and its deferred first-party intrinsic view.
#[derive(Debug)]
pub struct Puzzle2dPlaySnapshot {
    pub typed: std::sync::Arc<Puzzle2dSnapshot>,
    pub value: std::sync::OnceLock<std::sync::Arc<HostValue>>,
    derived: std::sync::OnceLock<std::sync::Arc<Puzzle2dDerivedForms>>,
}

/// 🧊️ The derived forms of one immutable root, allocated on first read so a root never pays for forms nobody reads and a funded handoff allocates nothing; clones that exist after the first read share them.
#[derive(Debug, Default)]
pub struct Puzzle2dDerivedForms {
    projection: Puzzle2dBoardProjection,
    entity_index: std::sync::OnceLock<Puzzle2dEntityIndex>,
    handle_count: std::sync::OnceLock<usize>,
}

/// ♻️ Every derived form retires as its own bounded field, so a filled cache never drops unreceipted inside the seed turn.
impl semio_framework_value::retirement::RetireOwned for Puzzle2dDerivedForms {
    type RetirementCursor = semio_framework_value::retirement_fields_type!(Puzzle2dBoardProjection, Option<Puzzle2dEntityIndex>, Option<usize>);
    fn retirement_seed(self) -> Self::RetirementCursor {
        let Self { projection, entity_index, handle_count } = self;
        semio_framework_value::retirement_fields_seed!(projection, entity_index.into_inner(), handle_count.into_inner())
    }
    fn retirement_birth_bytes(&self) -> Option<usize> { Some(std::mem::size_of::<Self::RetirementCursor>()) }
    fn controlled_retirement_supported() -> bool { true }
}

impl Puzzle2dPlaySnapshot {
    /// 📏️ Quotes the original typed Arc and empty projection header handoff.
    pub fn publish_typed_demand() -> (semio_framework_value::RetirementDemand,u64) {
        (semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Option<std::sync::Arc<Puzzle2dSnapshot>>>() + std::mem::size_of::<Self>() + std::mem::size_of::<Option<Self>>(), depth: 1, ..Default::default() },1)
    }

    /// 📤️ Moves the already funded typed Arc into a fresh root without projecting the original.
    pub fn publish_typed_from(source: &mut Option<std::sync::Arc<Puzzle2dSnapshot>>, output: &mut Option<Self>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::RetainedWorkOutcome {
        use semio_framework_value::retained_clone::{retained_clone_grant_admits,RetainedCloneProgress,RetainedCloneStep};
        let before=effect.performed_boundary();
        let result=(|| {
            if source.is_none() || output.is_some() {return Err(ValueError::invariant("play publication requires its original Arc and an empty output"));}
            let (demand,work)=Self::publish_typed_demand();
            if !retained_clone_grant_admits(effect.grant(),demand) || effect.remaining_work_units()?<work {return Ok(RetainedCloneStep::Progress(Default::default()));}
            if !effect.performed(work)? {return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"play publication exceeded its original work"));}
            *output=Some(Self {typed:source.take().expect("funded play publication source"),value:std::sync::OnceLock::new(),derived:std::sync::OnceLock::new()});
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress {copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })();
        semio_framework_value::RetainedWorkOutcome {result,work:effect.performed_since(before).expect("same original play publication receipt")}
    }

    /// 🎯️ Builds an immutable root from an admitted typed snapshot.
    pub fn new(typed: Puzzle2dSnapshot) -> Self {
        Self::from_typed(typed)
    }

    /// 🧬️ A root produced by typed mutation application; its `Value` projection is deferred.
    pub fn from_typed(typed: Puzzle2dSnapshot) -> Self {
        Self { typed: std::sync::Arc::new(typed), value: std::sync::OnceLock::new(), derived: std::sync::OnceLock::new() }
    }

    /// 👁️ The intrinsic view, materialized once per immutable root.
    pub fn value(&self) -> &HostValue {
        self.value.get_or_init(|| std::sync::Arc::new(semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(self.typed.as_ref())))).as_ref()
    }

    /// 🤝️ The legacy play projection as a shared root — what an owned tool event carries without copying the document.
    pub fn shared_value(&self) -> std::sync::Arc<HostValue> {
        std::sync::Arc::clone(self.value.get_or_init(|| std::sync::Arc::new(semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(self.typed.as_ref())))))
    }

    /// 🧹️ Drops every form derived from the typed root after it changed in place, so no clone's cell keeps serving the previous document.
    pub fn forget_derived(&mut self) {
        self.value = std::sync::OnceLock::new();
        self.derived = std::sync::OnceLock::new();
    }

    fn derived(&self) -> &Puzzle2dDerivedForms {
        self.derived.get_or_init(Default::default)
    }

    /// 🧊️ The board projection cell of this immutable root, shared with every scene built from it.
    pub fn board_projection(&self) -> Puzzle2dBoardProjection {
        self.derived().projection.clone()
    }

    /// 🗂️ The id index of this immutable root, built once.
    pub fn entity_index(&self) -> &Puzzle2dEntityIndex {
        self.derived().entity_index.get_or_init(|| Puzzle2dEntityIndex::new(self.value()))
    }

    /// 🔢️ The handles every node of this immutable root carries, counted once from the typed authority and shared with every clone; the extents, preflights and workspace sizing of the force layout and the redraw read it instead of recounting per command.
    pub fn handle_count(&self) -> usize {
        *self.derived().handle_count.get_or_init(|| self.typed.nodes.iter().map(|node| node.handles.len()).sum())
    }

    /// 🫱️ The typed authority as a shared root, for the same reason.
    pub fn shared_typed(&self) -> std::sync::Arc<Puzzle2dSnapshot> {
        std::sync::Arc::clone(&self.typed)
    }

    /// 🧬️ The typed authority, without materializing the legacy projection.
    pub fn typed(&self) -> &Puzzle2dSnapshot {
        self.typed.as_ref()
    }
}

impl Clone for Puzzle2dPlaySnapshot {
    fn clone(&self) -> Self {
        let value = std::sync::OnceLock::new();
        if let Some(projected) = self.value.get() {
            let _ = value.set(std::sync::Arc::clone(projected));
        }
        let derived = std::sync::OnceLock::new();
        if let Some(forms) = self.derived.get() {
            let _ = derived.set(std::sync::Arc::clone(forms));
        }
        Self { typed: std::sync::Arc::clone(&self.typed), value, derived }
    }
}

impl PartialEq for Puzzle2dPlaySnapshot {
    fn eq(&self, other: &Self) -> bool {
        self.typed == other.typed
    }
}

/// 🔗️ The play root shares one typed authority and caches its derived forms, so it clones deep through the shared-root cursor and projects through the owned-field projection.
impl semio_framework_value::retained_clone::SharedTypedRoot for Puzzle2dPlaySnapshot {
    type Typed = Puzzle2dSnapshot;
    fn typed(&self) -> &Puzzle2dSnapshot { Puzzle2dPlaySnapshot::typed(self) }
    fn typed_mut(&mut self) -> Option<&mut Puzzle2dSnapshot> {
        if self.value.get().is_some() || self.derived.get().is_some() { return None; }
        std::sync::Arc::get_mut(&mut self.typed)
    }
    fn from_shared_typed(typed: std::sync::Arc<Puzzle2dSnapshot>) -> Self { Self { typed, value: std::sync::OnceLock::new(), derived: std::sync::OnceLock::new() } }
    fn forget_derived(&mut self) { Puzzle2dPlaySnapshot::forget_derived(self) }
}
semio_framework_value::shared_typed_root_projection!(Puzzle2dPlaySnapshot);

/// 🌱️ Encodes the admitted typed authority through the native value port.
impl semio_framework_value::ToValue for Puzzle2dPlaySnapshot {
    fn to_value(&self) -> semio_framework_value::DslValue {
        semio_framework_value::ToValue::to_value(self.typed())
    }
    fn to_value_controlled(&self, control: &mut semio_framework_value::NativeEncodeControl<'_>) -> Result<semio_framework_value::DslValue, semio_framework_value::ValueError> { <Puzzle2dSnapshot as semio_framework_value::ToValue>::to_value_controlled(self.typed(), control) }
}

impl semio_framework_value::FromValue for Puzzle2dPlaySnapshot {
    fn from_value(value: semio_framework_value::DslValue) -> Result<Self, semio_framework_value::ValueError> {
        <Puzzle2dSnapshot as semio_framework_value::FromValue>::from_value(value).map(Self::from_typed)
    }
    fn from_value_controlled(value: &semio_framework_value::DslValue, control: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>) -> Result<Self, semio_framework_value::ValueError> { <Puzzle2dSnapshot as semio_framework_value::FromValue>::from_value_controlled(value, control).map(Self::from_typed) }
}

/// 🧒️ Composition view of the play snapshot: a puzzle 2d document owns no child artifacts.
impl semio_framework_schema_composition::ArtifactCompositionFields for Puzzle2dPlaySnapshot {
    fn visit_child_refs<'a, V: semio_framework_schema_composition::ChildRefVisitor<'a>>(&'a self, _visitor: &mut V) -> Result<(), V::Error> {
        Ok(())
    }
}

impl MutationDiff<Puzzle2dPlaySnapshot> for Puzzle2dDiff {


}

impl DiffAlgebra<Puzzle2dPlaySnapshot> for Puzzle2dDiff {

    fn is_empty(&self) -> bool {
        DiffAlgebra::<Puzzle2dSnapshot>::is_empty(self)
    }
}

impl Mutation<Puzzle2dPlaySnapshot> for Puzzle2dMutation {
    type Diff = Puzzle2dDiff;

    /// 🧷️ Not hand-written — see the identical note on `impl Mutation<Value>` above. The metadata
    /// is projection-independent, so this forwards to the derive's own table too, same as
    /// `may_emit_foreign_steps` already does immediately below.
    const DESCRIPTORS: &'static [protocol::MutationLeafDescriptor] = <Self as Mutation<Puzzle2dSnapshot>>::DESCRIPTORS;
    const INPUT_SCHEMAS: &'static [&'static str] = <Self as Mutation<Puzzle2dSnapshot>>::INPUT_SCHEMAS;
    const INPUT_SCHEMA_DOCUMENTS: &'static [&'static [&'static str]] = <Self as Mutation<Puzzle2dSnapshot>>::INPUT_SCHEMA_DOCUMENTS;

    fn input_schema(&self) -> Option<&'static str> {
        Mutation::<Puzzle2dSnapshot>::input_schema(self)
    }

    fn payload_value(&self) -> semio_framework_value::DslValue {
        Mutation::<Puzzle2dSnapshot>::payload_value(self)
    }

    fn with_payload_value(&self, value: semio_framework_value::DslValue) -> Result<Self, semio_framework_value::ValueError> {
        Mutation::<Puzzle2dSnapshot>::with_payload_value(self, value)
    }

    fn descriptor(&self) -> &'static protocol::MutationLeafDescriptor {
        <Self as Mutation<Puzzle2dSnapshot>>::descriptor(self)
    }

    fn inverse_rows(&self) -> usize {
        Mutation::<Puzzle2dSnapshot>::inverse_rows(self)
    }




    fn may_emit_foreign_steps(&self) -> bool {
        Mutation::<Puzzle2dSnapshot>::may_emit_foreign_steps(self)
    }
    fn from_payload_value(kind: &str, value: semio_framework_value::DslValue) -> Result<Self, semio_framework_value::ValueError> {
        <Self as Mutation<Puzzle2dSnapshot>>::from_payload_value(kind, value)
    }
    fn conflict_target(&self) -> Vec<String> {
        Mutation::<Puzzle2dSnapshot>::conflict_target(self)
    }
}

/// 🪪️ `kinds`/`semantics`/`label`/`target` are projection-independent (the derive-generated
/// `SemanticMutation<Puzzle2dSnapshot>` impl above never actually reads `Puzzle2dSnapshot` data in
/// any of the four), so this bridges the same vocabulary onto `Puzzle2dPlaySnapshot` by forwarding
/// straight through — the `SemanticMutation` twin of the `Mutation<Puzzle2dPlaySnapshot>` bridge
/// immediately above, needed so `.editor_mutation_roster::<Puzzle2dPlayApp>()` can register this
/// dialect's real semantic vocabulary against the play app's own `Snapshot` type.
impl protocol::SemanticMutation<Puzzle2dPlaySnapshot> for Puzzle2dMutation {
    fn kinds() -> &'static [protocol::SemanticDescriptor] {
        <Self as protocol::SemanticMutation<Puzzle2dSnapshot>>::kinds()
    }
    fn semantics(&self) -> &'static protocol::SemanticDescriptor {
        <Self as protocol::SemanticMutation<Puzzle2dSnapshot>>::semantics(self)
    }
    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        <Self as protocol::SemanticMutation<Puzzle2dSnapshot>>::label(self)
    }
    fn target(&self) -> Vec<String> {
        <Self as protocol::SemanticMutation<Puzzle2dSnapshot>>::target(self)
    }
}
protocol::typed_root_retained!(Puzzle2dPlaySnapshot; diff Puzzle2dDiff; mutation Puzzle2dMutation);
//#endregion 🔖️PlaySnapshot

/// ♻️ The typed authority retires through its own owner, then the deferred first-party host view, each as its own bounded cursor turn.
impl semio_framework_value::retirement::RetireOwned for Puzzle2dPlaySnapshot {
    type RetirementCursor = semio_framework_value::retirement_fields_type!(semio_framework_value::retirement::arc_custody::ArcLease<Puzzle2dSnapshot>, Option<semio_framework_value::retirement::arc_custody::ArcLease<HostValue>>, Option<semio_framework_value::retirement::arc_custody::ArcLease<Puzzle2dDerivedForms>>);
    fn retirement_seed(self) -> Self::RetirementCursor {
        let Self { typed, value, derived } = self;
        semio_framework_value::retirement_fields_seed!(semio_framework_value::retirement::arc_custody::ArcLease::new(typed), value.into_inner().map(semio_framework_value::retirement::arc_custody::ArcLease::new), derived.into_inner().map(semio_framework_value::retirement::arc_custody::ArcLease::new))
    }

    fn retirement_birth_bytes(&self) -> Option<usize> {
        Some(std::mem::size_of::<Self::RetirementCursor>())
    }

    fn controlled_retirement_supported() -> bool {
        true
    }
}

//#region 🚪️Codecs
/// 📦️ Packs through the typed authority, so the play kind shares `Puzzle2dSnapshot`'s derived record
/// layout and pack-schema identity.
impl pack::snapshot::ArtifactPack for Puzzle2dPlaySnapshot {
    

    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        self.typed().encode_pack_with(options)
    }

    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        <Puzzle2dSnapshot as pack::snapshot::ArtifactPack>::decode_pack_with(bytes, options).map(Self::from_typed)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> { Self::decode_pack_from_source_owned(source, options) }

    fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> {
        <Puzzle2dSnapshot as pack::snapshot::ArtifactPack>::record_spec()
    }
}

impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for Puzzle2dPlaySnapshot {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}

fn sqlite_snapshot_codec() -> Option<store::os_store::serialization::ArtifactSqliteSnapshotCodec> {
        Some(<Self as store::os_store::ArtifactSqliteSnapshotOperations>::sqlite_codec())
    }
}

impl pack::snapshot::ArtifactDsl for Puzzle2dPlaySnapshot {
    const EXTENSION: &'static str = "puzzle2d-play";

    fn envelope_id() -> &'static str {
        <Puzzle2dSnapshot as pack::snapshot::ArtifactDsl>::envelope_id()
    }

    fn parse_dsl(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        <Puzzle2dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text).map(Self::from_typed)
    }

    fn print_dsl(&self) -> String {
        <Puzzle2dSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(self.typed())
    }
}

/// 🎮️ Persists the editor's typed authority through the declared board schema.
impl ArtifactSqliteSnapshotHost for crate::Puzzle2dPlaySnapshot{
 
 
 
 fn decode_sqlite_snapshot_native(payload:&store::io_schema::IoPayload,control:&mut SqliteSnapshotControl<'_>,native_control: &mut semio_os_kernel::NativeSnapshotDecodeOwner<'_, '_>,output:&mut Option<store::os_store::serialization::SnapshotReceivingOutput<Self>>)->store::os_store::serialization::SnapshotReceivingOutcome {
  let limits=control.limits();if let Err(error)=(||->Result<(),semio_framework_value::ValueError>{semantic_cells::extent(limits)?;Ok(())})(){return semio_framework_value::RetainedWorkOutcome{result:Err(store::sqlite_snapshot::SqliteStageFailure::NotStarted(error)),work:0}}store::decode_sqlite_snapshot_record_native(payload,<Puzzle2dSnapshot as pack::snapshot::ArtifactDsl>::envelope_id(),Puzzle2dSnapshot::__dsl_spec_producer(), &mut |record,snapshot_output,native| { let constructed: Result<_, ValueError> = (|| {
   semantic_cells::admit_record(record,limits,native)?;
   native.charge(size_of::<Puzzle2dSnapshot>()+2*size_of::<usize>())?;
   Puzzle2dSnapshot::__dsl_from_record_controlled(record,native).map(Self::from_typed)
  })(); *snapshot_output = Some(constructed?); Ok(()) },control,native_control,output)}
 fn preflight_sqlite_snapshot_encoding(&self,encoding:SnapshotEncoding,control:&mut SqliteSnapshotControl<'_>)->Result<(),ValueError>{self.typed().preflight_sqlite_snapshot_encoding(encoding,control)}
 fn encode_sqlite_snapshot_native(&self,encoding:SnapshotEncoding,control:&mut SqliteSnapshotControl<'_>,native_owner:&mut semio_os_kernel::NativeSnapshotEncodeOwner<'_, '_>,output:&mut Option<store::os_store::serialization::SnapshotReceivingOutput<store::io_schema::IoPayload>>)->store::os_store::serialization::SnapshotReceivingOutcome {self.typed().encode_sqlite_snapshot_native(encoding,control,native_owner,output)}
 fn validate_sqlite_snapshot_subset(&self,dialect:&semio_framework_artifact_reference::ArtifactDialect,database:&SqliteDatabase,control:&mut SqliteSnapshotControl<'_>)->store::io_schema::IoResult<()>{self.typed().validate_sqlite_snapshot_subset(dialect,database,control)}
}

impl pack::snapshot::ArtifactSqliteSnapshot for crate::Puzzle2dPlaySnapshot {
const SQLITE_SCHEMA:&'static str=<Puzzle2dSnapshot as pack::snapshot::ArtifactSqliteSnapshot>::SQLITE_SCHEMA;
fn to_sqlite_database(&self,control:&mut SqliteSnapshotControl<'_>)->Result<SqliteDatabase,ValueError>{self.typed().to_sqlite_database(control)}
fn from_sqlite_database(database:&SqliteDatabase,control:&mut SqliteSnapshotControl<'_>)->Result<Self,ValueError>{
  let bytes=size_of::<Puzzle2dSnapshot>().checked_add(2*size_of::<usize>()).ok_or_else(||ValueError::new(ValueRefusalKind::OwnershipLimit,"Play authority allocation overflow"))?;
  restore_authority(database,control,bytes).map(Self::from_typed)
 }
}
//#endregion 🚪️Codecs

#[cfg(test)]
#[path = "🧪️publication.rs"]
mod publication_tests;

#[cfg(test)]
#[path = "🧪️shared-root.rs"]
mod shared_root_tests;
