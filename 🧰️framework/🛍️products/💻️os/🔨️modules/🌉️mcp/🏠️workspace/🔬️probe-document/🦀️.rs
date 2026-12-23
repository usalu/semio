//! 🔬️ The generic JSON-valued probe document: snapshot, diff, mutation, store and the codecs it mounts.

use store::SpaceMember as _;
use crate::probe_json;

//#region 🔖️ProbeDocument

/// 🧪️ A generic, single-JSON-value document kind this crate owns outright — used ONLY to exercise [Design notes](README.md#source-notes-8).
pub const PROBE_SCHEMA: &str = "os.agent.probe/v1";

pub const PROBE_PACK_SCHEMA_HASH: &str = "0302ac7cf70cd2452759542a24931331935527fb9388bb6967cbc0575ccf728e";

pub const PROBE_SURFACE_ID: &str = "os.mcp.probe.editor";

pub fn probe_record_spec() -> semio_framework_dsl_record::RecordSpec {
    semio_framework_dsl_record::RecordSpec::new(Some("probe"), semio_framework_dsl_record::RecordLayout::Inline, vec![semio_framework_dsl_record::FieldSpec::new(0, "value", semio_framework_dsl_record::Shape::Value)])
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize, semio_framework_value::RetireOwned)]
pub struct ProbeSnapshot(pub semio_framework_value::DslValue);

impl Default for ProbeSnapshot {
    fn default() -> Self { Self(semio_framework_value::DslValue::Null) }
}

impl pack::snapshot::ArtifactDsl for ProbeSnapshot {
    const EXTENSION: &'static str = "probe";

    fn parse_dsl(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        probe_json::parse(text).map(ProbeSnapshot).map_err(|error| semio_framework_diagnostic::TextError::new(error.kind, error.to_string(), semio_framework_diagnostic::TextSpan::at(0, 0)))
    }

    fn print_dsl(&self) -> String {
        probe_json::print(&self.0).expect("Probe snapshot contains a valid JSON value")
    }
}

/// 🧩️ The JSON node tree declares no artifact child or link references.
impl semio_framework_schema_composition::ArtifactCompositionFields for ProbeSnapshot {
    fn visit_child_refs<'a, V: semio_framework_schema_composition::ChildRefVisitor<'a>>(&'a self, _visitor: &mut V) -> Result<(), V::Error> {
        Ok(())
    }
}

impl pack::snapshot::ArtifactPack for ProbeSnapshot {
    /// 🪶️ Publishes this owner's actual relational snapshot capability.
    

    fn encode_pack_with(&self, _options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        probe_json::print(&self.0).map(String::into_bytes).map_err(store::PackError::from)
    }

    fn decode_pack_with(bytes: &[u8], _options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let text = std::str::from_utf8(bytes).map_err(|_| store::PackError::from(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "Probe JSON input is not UTF8")))?;
        probe_json::parse(text).map(ProbeSnapshot).map_err(store::PackError::from)
    }

    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let mut text = vec![0u8; source.byte_len()];
        source.read_bytes(0, &mut text);
        <Self as pack::snapshot::ArtifactPack>::decode_pack_with(&text, options)
    }

    fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> {
        Some(probe_record_spec())
    }
}

impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for ProbeSnapshot {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}

fn sqlite_snapshot_codec() -> Option<store::os_store::serialization::ArtifactSqliteSnapshotCodec> {
        Some(<Self as store::os_store::ArtifactSqliteSnapshotOperations>::sqlite_codec())
    }
}

impl store::ArtifactPackReceiving for ProbeSnapshot {
 fn receive_pack(bytes:&[u8],output:&mut Option<Self>,owner:&mut store::NativeSnapshotDecodeOwner<'_,'_>)->semio_framework_value::RetainedWorkOutcome<(),store::NativeSnapshotFailure>{
  if let Err(error)=owner.native().checkpoint(){return semio_framework_value::RetainedWorkOutcome{result:Err(error.into()),work:0}}
  let text=match std::str::from_utf8(bytes){Ok(text)=>text,Err(_)=>return semio_framework_value::RetainedWorkOutcome{result:Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"Probe receiving JSON input is not UTF8").into()),work:0}};
  probe_json::receive_snapshot(text,output,owner)
 }
}

/// 🌉️ Projects the first-party tree through its original controlled value implementation.
impl semio_framework_value::ToValue for ProbeSnapshot {
    fn to_value(&self) -> semio_framework_value::DslValue {
        self.0.clone()
    }
    fn to_value_controlled(&self, control: &mut semio_framework_value::NativeEncodeControl<'_>) -> Result<semio_framework_value::DslValue, semio_framework_value::ValueError> { semio_framework_value::ToValue::to_value_controlled(&self.0, control) }
}

impl semio_framework_value::FromValue for ProbeSnapshot {
    fn from_value(value: semio_framework_value::DslValue) -> Result<Self, semio_framework_value::ValueError> {
        probe_json::validate(&value)?;
        Ok(ProbeSnapshot(value))
    }
    fn from_value_controlled(value: &semio_framework_value::DslValue, control: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>) -> Result<Self, semio_framework_value::ValueError> { probe_json::validate_with(value, &mut |_| control.checkpoint())?; <semio_framework_value::DslValue as semio_framework_value::FromValue>::from_value_controlled(value, control).map(Self) }
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize, semio_framework_value::RetireOwned)]
pub struct ProbeDiff(pub semio_framework_value::DslValue);

impl Default for ProbeDiff {
    fn default() -> Self { Self(semio_framework_value::DslValue::Null) }
}

impl store::DiffAlgebra<ProbeSnapshot> for ProbeDiff {


    fn is_empty(&self) -> bool {
        false
    }
}
impl store::ColdDiffAlgebra<ProbeSnapshot> for ProbeDiff {
fn inverse(&self, base: &ProbeSnapshot) -> Self {
        ProbeDiff(base.0.clone())
    }
}

impl store::MutationDiff<ProbeSnapshot> for ProbeDiff {}
impl store::ColdMutationDiff<ProbeSnapshot> for ProbeDiff {
    fn apply(&self, base: &mut ProbeSnapshot, capability: store::ApplyCapability) -> store::MutationApplyResult<()> {
        store::PreparedField::new(ProbeSnapshot(self.0.clone()),drop,capability).install(base);Ok(())
    }

    fn absorb(&mut self, other: Self) {
        self.0 = other.0;
    }
}

/// 🔄️ Preserves the first-party replacement tree and its original controlled projection.
impl semio_framework_value::ToValue for ProbeDiff {
    fn to_value(&self) -> semio_framework_value::DslValue {
        self.0.clone()
    }
    fn to_value_controlled(&self, control: &mut semio_framework_value::NativeEncodeControl<'_>) -> Result<semio_framework_value::DslValue, semio_framework_value::ValueError> { semio_framework_value::ToValue::to_value_controlled(&self.0, control) }
}

impl semio_framework_value::FromValue for ProbeDiff {
    fn from_value(value: semio_framework_value::DslValue) -> Result<Self, semio_framework_value::ValueError> {
        probe_json::validate(&value)?;
        Ok(ProbeDiff(value))
    }
    fn from_value_controlled(value: &semio_framework_value::DslValue, control: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>) -> Result<Self, semio_framework_value::ValueError> { probe_json::validate_with(value, &mut |_| control.checkpoint())?; <semio_framework_value::DslValue as semio_framework_value::FromValue>::from_value_controlled(value, control).map(Self) }
}

/// 🧪️ Replaces the complete ordered JSON node tree.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize, semio_framework_value::RetireOwned, semio_framework_value::ToValue, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum ProbeMutation {
    SetValue(semio_framework_value::DslValue),
}

/// 🧷️ Declares the atomic whole-tree replacement operation and its language surfaces.
const PROBE_SET_VALUE_DESCRIPTOR: store::MutationLeafDescriptor = store::MutationLeafDescriptor {
    schema_version: 1,
    owner: "os/mcp/workspace/🧬️mutations/set-value",
    semantic_kind: "set-value",
    display_name: "Set Value",
    emoji: "🧪",
    aggregate_variant: "SetValue",
    payload_schema: PROBE_SCHEMA,
    text_opcode: None,
    binary_tag: None,
    invertibility: store::MutationInvertibility::ExplicitMutation,
    diff_participation: store::MutationDiffParticipation::Detect,
    outcome_classes: &[store::MutationOutcomeClass::Applied],
    composition: store::MutationComposition::Atomic,
    required_language_surfaces: &[store::MutationLanguageSurface::Rust],
};

impl store::Mutation<ProbeSnapshot> for ProbeMutation {
    type Diff = ProbeDiff;
    const DESCRIPTORS: &'static [store::MutationLeafDescriptor] = &[PROBE_SET_VALUE_DESCRIPTOR];

    fn descriptor(&self) -> &'static store::MutationLeafDescriptor {
        &Self::DESCRIPTORS[0]
    }




}
impl store::ColdMutation<ProbeSnapshot> for ProbeMutation {
type ReferenceDiff= ProbeDiff;
fn diff(&self, _base: &ProbeSnapshot) -> store::MutationOutcome<ProbeDiff> {
        let ProbeMutation::SetValue(value) = self;
        store::MutationOutcome::new(ProbeDiff(value.clone()))
    }
fn inverse(&self, base: &ProbeSnapshot) -> Result<Vec<Self>, semio_framework_value::ValueError> {
    Ok((|| {
        vec![ProbeMutation::SetValue(base.0.clone())]
    
    })())
}
}

/// 🫴️ Moves a validated replacement payload from its single declared variant.
impl semio_framework_value::FromValue for ProbeMutation {
    fn from_value(value: semio_framework_value::DslValue) -> Result<Self, semio_framework_value::ValueError> {
        let semio_framework_value::DslValue::Object(entries) = value else {
            return Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("expected a one-key `{}` object, found {value:?}", PROBE_SET_VALUE_DESCRIPTOR.aggregate_variant)));
        };
        match <[(String, semio_framework_value::DslValue); 1]>::try_from(entries) {
            Ok([(key, payload)]) if key == PROBE_SET_VALUE_DESCRIPTOR.aggregate_variant => { probe_json::validate(&payload)?; Ok(ProbeMutation::SetValue(payload)) },
            Ok([(key, _)]) => Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("unknown variant `{key}`, expected `{}`", PROBE_SET_VALUE_DESCRIPTOR.aggregate_variant))),
            Err(entries) => Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("expected exactly one variant key, found {}", entries.len()))),
        }
    }
    fn from_value_controlled(value: &semio_framework_value::DslValue, control: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>) -> Result<Self, semio_framework_value::ValueError> {
        control.checkpoint()?;
        let semio_framework_value::DslValue::Object(entries) = value else { return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "Probe mutation requires a single variant object")) };
        let [(key, payload)] = entries.as_slice() else { return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "Probe mutation requires exactly one variant")) };
        if key != PROBE_SET_VALUE_DESCRIPTOR.aggregate_variant { return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "Probe mutation variant is unknown")) }
        probe_json::validate_with(payload, &mut |_| control.checkpoint())?;
        <semio_framework_value::DslValue as semio_framework_value::FromValue>::from_value_controlled(payload, control).map(Self::SetValue)
    }
}

impl store::OpText for ProbeMutation {
    fn print_op(&self) -> String {
        let ProbeMutation::SetValue(value) = self;
        probe_json::print(value).expect("Probe mutation contains a valid JSON value")
    }

    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        probe_json::parse(line).map(ProbeMutation::SetValue).map_err(|error| semio_framework_diagnostic::TextError::new(error.kind, error.to_string(), semio_framework_diagnostic::TextSpan::at(0, 0)))
    }
}

impl store::OpBinary for ProbeMutation {
    fn encode_op(&self) -> Result<Vec<u8>, store::ProtocolError> {
        let ProbeMutation::SetValue(value) = self;
        probe_json::print(value).map(String::into_bytes).map_err(|error| store::ProtocolError::Malformed { what: "probe-op", offset: 0, detail: error.to_string() })
    }

    fn decode_op(bytes: &[u8]) -> Result<Self, store::ProtocolError> {
        let text = std::str::from_utf8(bytes).map_err(|error| store::ProtocolError::Malformed { what: "probe-op", offset: 0, detail: error.to_string() })?;
        probe_json::parse(text).map(ProbeMutation::SetValue).map_err(|error| store::ProtocolError::Malformed { what: "probe-op", offset: 0, detail: error.to_string() })
    }
}

pub type ProbeStore = store::ArtifactStore<ProbeSnapshot, ProbeMutation>;

struct ProbeIdentityWork(semio_framework_job::OriginalRetirementTurn);

impl store::os_vcs::io::binary::entity_identity::control::IdentityWorkLender for ProbeIdentityWork {
    fn lend(
        &mut self,
        control: &mut semio_framework_value::NativeEncodeControl<'_>,
        operation: &mut dyn FnMut(&mut semio_framework_value::NativeEncodeControl<'_>) -> Result<(), semio_framework_value::ValueError>,
    ) -> Result<(), semio_framework_value::ValueError> {
        self.0.with_native_encoder_work(control, operation)
    }
}

/// 🪪️ Funds local probe authoring with one bounded original host turn.
pub fn probe_authoring_identity<'a>(
    observer: &'a mut store::os_vcs::io::binary::entity_identity::control::Observer<'a>,
    grant: semio_framework_value::RetainedCloneGrant,
    fuel: u64,
    maximum_microseconds: u64,
) -> Result<store::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'a>, semio_framework_value::ValueError> {
    use semio_framework_job::{OriginalRetirementPump, default_now_us};
    use semio_framework_value::ValueError;
    use store::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority;

    let deadline = default_now_us().and_then(|now| now.checked_add(maximum_microseconds))
        .ok_or_else(|| ValueError::invariant("probe authoring requires an admitted host deadline"))?;
    let work = OriginalRetirementPump::new().turn(fuel, deadline, default_now_us, grant)?;
    Ok(EntityIdentityAuthority::new(grant.maximum_capacity_bytes, observer)?.with_work_lender(Box::new(ProbeIdentityWork(work))))
}

/// 🔒️ Registers the probe codec exactly once per process — mirrors
/// `🏪️store/🔄️sync/🦀️.rs`'s own test-only `ensure_demo_codec_registered`, but real (not
/// `#[cfg(test)]`): the backbone actor needs the registered `ArtifactCodec` to turn a local `Edit`
/// into a schema-agnostic wire `MutationEnvelope` it can persist/replicate.
pub fn ensure_probe_codec_registered() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        store::os_store::codec_registry::register_document_codec(store::artifact_codec::<ProbeSnapshot, ProbeMutation>(PROBE_SCHEMA)).expect("register MCP probe codec");
    });
}

/// 🔐️ The one real owner catalog every `ProbeStore` installs right after construction [Design notes](README.md#source-notes-257).
pub fn probe_store_owners() -> store::os_store::document_store_owners::DocumentStoreOwners<ProbeSnapshot, ProbeMutation> {
    store::os_store::document_store_owners::funded_bounded_artifact_store_owners::<ProbeSnapshot, ProbeMutation>().expect("Probe first-party store retirement catalog")
}

/// 📸️ The snapshot pack of the probe store's head.
pub fn probe_head_pack(probe: &ProbeStore) -> Vec<u8> {
    <ProbeSnapshot as pack::snapshot::ArtifactPack>::encode_pack(probe.snapshot_ref())
}

const PROBE_STORE_GRANT: semio_framework_value::RetainedCloneGrant = semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 65_536, maximum_capacity_bytes: 134_217_728, maximum_release_bytes: 134_217_728, maximum_depth: 256 };

/// ♻️ Releases the states an edit replaced, so a long run of edits never fills the store's fixed retirement table.
pub fn release_replaced_probe_states(probe: &mut ProbeStore) -> Result<(), semio_framework_value::ValueError> {
    while probe.has_pending_maintenance_retirements() {
        if matches!(probe.maintenance_retirements_step_cold(PROBE_STORE_GRANT)?, semio_framework_value::RetainedCloneStep::Progress(progress) if progress == Default::default()) {
            return Ok(());
        }
    }
    Ok(())
}

/// 🚪️ Drains one `ProbeStore` to `ArtifactStore::drop`'s exact terminal-empty witness before [Design notes](README.md#source-notes-271).
pub fn close_probe_store_to_terminal(mut probe_store: ProbeStore) {
    const PROBE_STORE_CLOSE_MAXIMUM_STALLED_TURNS: usize = 20_000;
    const PROBE_STORE_CLOSE_BLOCKED_BACKOFF: std::time::Duration = std::time::Duration::from_millis(1);
    let mut stalled = 0;
    while stalled < PROBE_STORE_CLOSE_MAXIMUM_STALLED_TURNS {
        let grant = PROBE_STORE_GRANT;
        match probe_store.close_owned_step_cold(grant) {
            Ok(semio_framework_value::RetainedCloneStep::Complete(progress)) => {
                assert!(progress.fits(grant), "Probe store close exceeded the original caller turn");
                assert!(probe_store.close_owned_terminal_is_empty(), "probe store close driver reported Complete without its exact terminal-empty witness");
                return;
            }
            Ok(semio_framework_value::RetainedCloneStep::Progress(progress)) => {
                assert!(progress.fits(grant), "Probe store close exceeded the original caller turn");
                if progress == semio_framework_value::RetainedCloneProgress::default() {
                    stalled += 1;
                    std::thread::sleep(PROBE_STORE_CLOSE_BLOCKED_BACKOFF);
                } else {
                    stalled = 0;
                }
            },
            Err(error) => {
                eprintln!("[probe-store-close] cannot reach terminal-empty: {error}");
                return;
            }
        }
    }
    eprintln!("[probe-store-close] did not reach terminal-empty within its bounded stalled turns");
}

//#endregion 🔖️ProbeDocument

#[path="📥️receiving/🦀️.rs"]
mod original_mutation_receiving;
pub use original_mutation_receiving::ProbeMutationReceiving;
