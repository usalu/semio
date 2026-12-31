//! 📦️ Canonical Acoustic room snapshot and revision-checked mutation codec.

use semio_acoustic_simulation::{journal, validate_scene};
use semio_framework_diagnostic::{TextError, TextSpan};
use semio_framework_value::{DslValue, FromValue, ToValue, ValueError, ValueRefusalKind};
use semio_os_kernel as protocol;
use protocol::{ColdDiffAlgebra, ColdMutation, ColdMutationDiff, DiffAlgebra, DiffRegions, Mutation, MutationApplyError, MutationApplyResult, MutationDiff, MutationOutcome, TouchedPaths};

const SCHEMA: &str = include_str!("../../../../✏️s/🔌️plugins/🔊️acoustic/🔨️modules/🧮️simulation/📦️packages/🦀️rust/journal.schema.json");

fn invalid(message: impl Into<String>) -> ValueError {
    ValueError::new(ValueRefusalKind::InvalidValue, message)
}

fn same_value(left: &DslValue, right: &DslValue) -> bool {
    match (left, right) {
        (DslValue::Object(a), DslValue::Object(b)) => a.len() == b.len() && a.iter().all(|(key, value)| b.iter().find(|(other, _)| other == key).is_some_and(|(_, other)| same_value(value, other))),
        (DslValue::Array(a), DslValue::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same_value(a, b)),
        (DslValue::Number(a), DslValue::Number(b)) => a.as_f64() == b.as_f64(),
        _ => left == right,
    }
}

/// 📸️ A complete validated Acoustic scene at a JSON-safe journal revision.
#[derive(Clone, Debug, semio_framework_value::RetireOwned)]
pub struct AcousticSnapshot { pub revision: u64, pub scene: DslValue }

impl PartialEq for AcousticSnapshot {
    fn eq(&self, other: &Self) -> bool { self.revision == other.revision && same_value(&self.scene, &other.scene) }
}
impl Default for AcousticSnapshot {
    fn default() -> Self { Self { revision: 0, scene: super::wire::encode_scene(semio_acoustic_simulation::default_scene()) } }
}
impl AcousticSnapshot {
    fn validated(&self) -> Result<journal::State, ValueError> {
        if self.revision > journal::MAX_REVISION { return Err(invalid("Acoustic revision exceeds the safe integer range")); }
        let scene = super::wire::decode_scene(&self.scene).map_err(invalid)?;
        let errors = validate_scene(&scene);
        if !errors.is_empty() { return Err(invalid(errors.join("; "))); }
        Ok(journal::State { revision: self.revision, scene })
    }
}

/// 🧬️ One journal command against an explicitly expected revision.
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub struct AcousticMutation { pub expected_revision: u64, pub change: DslValue }

/// 🔀️ Ordered guarded scene transitions used by the store.
#[derive(Clone, Debug, PartialEq)]
pub struct AcousticEdit { pub before: AcousticSnapshot, pub after: AcousticSnapshot }

/// 📚️ An ordered collection of guarded transitions.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AcousticDiff { pub edits: Vec<AcousticEdit> }

fn validate_snapshot(snapshot: &AcousticSnapshot) -> Result<(), ValueError> { snapshot.validated().map(|_| ()) }
fn validate_mutation(mutation: &AcousticMutation) -> Result<(), ValueError> {
    if mutation.expected_revision > journal::MAX_REVISION { return Err(invalid("Acoustic revision exceeds the safe integer range")); }
    super::wire::decode_change(&mutation.change).map_err(invalid)?;
    Ok(())
}

impl semio_framework_pack_json::ArtifactCanonicalJsonTree for AcousticMutation {
    fn canonical_tree_node(&self) -> Result<semio_framework_pack_json::ArtifactCanonicalJsonNode<'_>, ValueError> { Ok(semio_framework_pack_json::ArtifactCanonicalJsonNode::Object(2)) }
    fn canonical_tree_child(&self, ordinal: usize) -> Result<&dyn semio_framework_pack_json::ArtifactCanonicalJsonTree, ValueError> {
        match ordinal { 0 => Ok(&self.expected_revision), 1 => Ok(&self.change), _ => Err(invalid("Acoustic mutation canonical child ordinal is absent")) }
    }
    fn canonical_tree_key(&self, ordinal: usize) -> Result<semio_framework_pack_json::ArtifactCanonicalJsonText<'_>, ValueError> {
        ["expectedRevision", "change"].get(ordinal).map(|key| (*key).into()).ok_or_else(|| invalid("Acoustic mutation canonical key ordinal is absent"))
    }
}

semio_framework_value_derive::value_codec! { #[value(deny_unknown_fields, validate = "validate_snapshot")] struct AcousticSnapshot { pub revision:u64, pub scene:DslValue } }
semio_framework_value_derive::value_codec! { #[value(deny_unknown_fields, rename_all = "camelCase", validate = "validate_mutation")] struct AcousticMutation { pub expected_revision:u64, pub change:DslValue } }
semio_framework_value_derive::value_codec! { #[value(deny_unknown_fields)] struct AcousticEdit { pub before:AcousticSnapshot, pub after:AcousticSnapshot } }
semio_framework_value_derive::value_codec! { #[value(deny_unknown_fields)] struct AcousticDiff { pub edits:Vec<AcousticEdit> } }
semio_framework_dsl_record_derive::record_binding! { struct AcousticSnapshot { pub revision:u64, pub scene:DslValue } }
semio_framework_dsl_record_derive::record_binding! { #[dsl(keyword="acoustic-room-edit")] struct AcousticMutation { #[dsl(key="expectedRevision")] pub expected_revision:u64, pub change:DslValue } }

impl MutationDiff<AcousticSnapshot> for AcousticDiff {}
impl ColdMutationDiff<AcousticSnapshot> for AcousticDiff {
    fn absorb(&mut self, other: Self) { self.edits.extend(other.edits); }
    fn apply(&self, base: &mut AcousticSnapshot, capability: protocol::ApplyCapability) -> MutationApplyResult<()> {
        let mut prepared = protocol::PreparedField::new(base.clone(), <Self as MutationDiff<AcousticSnapshot>>::retire_projection, capability);
        let next = prepared.value_mut();
        next.validated().map_err(|error| MutationApplyError::new("acoustic.snapshot.invalid", error.to_string()))?;
        for edit in &self.edits {
            if *next != edit.before { return Err(MutationApplyError::new("acoustic.revision.conflict", "Acoustic room changed since this diff was authored")); }
            edit.after.validated().map_err(|error| MutationApplyError::new("acoustic.snapshot.invalid", error.to_string()))?;
            if edit.before.revision.abs_diff(edit.after.revision) != 1 { return Err(MutationApplyError::new("acoustic.revision.invalid", "Acoustic diff revisions must be adjacent")); }
            *next = edit.after.clone();
        }
        prepared.install(base);
        Ok(())
    }
}
impl DiffAlgebra<AcousticSnapshot> for AcousticDiff {
    fn is_empty(&self) -> bool { self.edits.is_empty() }
}
impl ColdDiffAlgebra<AcousticSnapshot> for AcousticDiff {
    fn inverse(&self, _base: &AcousticSnapshot) -> Self {
        Self { edits: self.edits.iter().rev().map(|edit| AcousticEdit { before: edit.after.clone(), after: edit.before.clone() }).collect() }
    }
}
impl DiffRegions for AcousticDiff {
    fn touches(&self) -> TouchedPaths { TouchedPaths::new(if self.edits.is_empty() { Vec::new() } else { vec!["revision".to_owned(), "scene".to_owned()] }) }
}

const EDIT_DESCRIPTOR: protocol::MutationLeafDescriptor = protocol::MutationLeafDescriptor {
    schema_version: 1,
    owner: "🌎️hub/🧩️compositions/🔊️acoustic/🧩️component/📦️room-codec.rs",
    semantic_kind: "acoustic-room-edit",
    display_name: "Acoustic Room Edit",
    emoji: "🔊️",
    aggregate_variant: "AcousticMutation",
    payload_schema: SCHEMA,
    text_opcode: Some("acoustic-room-edit"),
    binary_tag: Some(1),
    invertibility: protocol::MutationInvertibility::ExplicitMutation,
    diff_participation: protocol::MutationDiffParticipation::Detect,
    outcome_classes: &[protocol::MutationOutcomeClass::Applied, protocol::MutationOutcomeClass::Rejected],
    composition: protocol::MutationComposition::Atomic,
    required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::Typescript, protocol::MutationLanguageSurface::JsonSchema],
};

impl Mutation<AcousticSnapshot> for AcousticMutation {
    type Diff = AcousticDiff;
    const DESCRIPTORS: &'static [protocol::MutationLeafDescriptor] = &[EDIT_DESCRIPTOR];
    fn descriptor(&self) -> &'static protocol::MutationLeafDescriptor { &EDIT_DESCRIPTOR }
    fn conflict_target(&self) -> Vec<String> { vec!["scene".into()] }
}
impl ColdMutation<AcousticSnapshot> for AcousticMutation {
    type ReferenceDiff = AcousticDiff;
    fn diff(&self, base: &AcousticSnapshot) -> MutationOutcome<AcousticDiff> {
        let result = (|| {
            let state = base.validated().map_err(|error| error.to_string())?;
            let change = super::wire::decode_change(&self.change)?;
            let command = journal::Command { expected_revision: self.expected_revision, change };
            let event = journal::decide(&state, &command).map_err(|error| format!("{error:?}"))?;
            let next = journal::apply(&state, &event).map_err(|error| format!("{error:?}"))?;
            let after = AcousticSnapshot { revision: next.revision, scene: super::wire::encode_scene(next.scene) };
            Ok::<_, String>(AcousticDiff { edits: vec![AcousticEdit { before: base.clone(), after }] })
        })();
        match result {
            Ok(diff) => MutationOutcome::new(diff),
            Err(message) => MutationOutcome::error("acoustic.room.rejected", message, vec!["scene".into()]),
        }
    }
    fn inverse(&self, base: &AcousticSnapshot) -> Result<Vec<Self>, ValueError> {
        let state = base.validated()?;
        validate_mutation(self)?;
        let change = super::wire::decode_change(&self.change).map_err(invalid)?;
        journal::decide(&state, &journal::Command { expected_revision: self.expected_revision, change }).map_err(|error| invalid(format!("{error:?}")))?;
        let expected_revision = base.revision.checked_add(1).filter(|revision| *revision < journal::MAX_REVISION).ok_or_else(|| invalid("Acoustic revision cannot be undone"))?;
        let change = DslValue::object([("type".into(), DslValue::String("replaceScene".into())), ("scene".into(), base.scene.clone())]);
        Ok(vec![Self { expected_revision, change }])
    }
}

impl semio_framework_pack::snapshot::ArtifactDsl for AcousticSnapshot {
    const EXTENSION: &'static str = "acoustic";
    fn envelope_id() -> &'static str { "acoustic.room" }
    fn parse_dsl(text: &str) -> Result<Self, TextError> {
        let (envelope, body) = protocol::semio_format::split_text_preamble(text).map_err(|error| TextError::from_value_error(error.into_value_error(), TextSpan::at(1,1)))?;
        if !envelope.matches_identity(Self::envelope_id(), protocol::semio_format::Component::Dsl, 1) { return Err(TextError::new(ValueRefusalKind::InvalidValue, "Acoustic logical Text envelope mismatch", TextSpan::at(1,1))); }
        let snapshot = Self::__dsl_from_record(&semio_framework_dsl_record::parse_exact(body, &Self::__dsl_spec(), &Default::default())?)?;
        snapshot.validated().map_err(|error| TextError::from_value_error(error, TextSpan::at(1,1)))?;
        Ok(snapshot)
    }
    fn print_dsl(&self) -> String {
        let body = semio_framework_dsl_record::print(&self.__dsl_to_record(), &Self::__dsl_spec(), semio_framework_dsl_record::JoinMode::Document);
        let envelope = protocol::semio_format::SemioEnvelope::from_envelope_id(Self::envelope_id(), protocol::semio_format::Component::Dsl, 1).expect("declared Acoustic envelope");
        protocol::semio_format::wrap_text(&envelope, &body)
    }
}

impl semio_framework_pack::snapshot::ArtifactPack for AcousticSnapshot {
    fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> { Some(Self::__dsl_spec()) }
    fn encode_pack_with(&self, options: &protocol::PackEncodeOptions) -> Result<Vec<u8>, protocol::PackError> {
        self.validated().map_err(protocol::PackError::from)?;
        let body = protocol::os_pack::record::encode_document(&Self::__dsl_spec(), &self.__dsl_to_record(), options).map_err(protocol::PackError::from)?;
        let envelope = protocol::semio_format::SemioEnvelope::from_envelope_id(<Self as semio_framework_pack::snapshot::ArtifactDsl>::envelope_id(), protocol::semio_format::Component::Pack, 1).map_err(|error| protocol::PackError::from(error.into_value_error()))?;
        Ok(protocol::semio_format::wrap_binary(&envelope, &body))
    }
    fn decode_pack_with(bytes: &[u8], options: &protocol::PackDecodeOptions) -> Result<Self, protocol::PackError> {
        let (envelope, body) = protocol::semio_format::unwrap_binary(bytes).map_err(|error| protocol::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as semio_framework_pack::snapshot::ArtifactDsl>::envelope_id(), protocol::semio_format::Component::Pack, 1) { return Err(protocol::PackError::from(invalid("Acoustic logical Pack envelope mismatch"))); }
        let snapshot = Self::__dsl_from_record(&protocol::os_pack::record::decode_document(&body, &Self::__dsl_spec(), options).map_err(protocol::PackError::from)?.0).map_err(protocol::PackError::from)?;
        snapshot.validated().map_err(protocol::PackError::from)?;
        Ok(snapshot)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &protocol::PackDecodeOptions) -> Result<Self, protocol::PackError> {
        let (envelope, body) = protocol::semio_format::unwrap_binary_source(source).map_err(|error| protocol::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as semio_framework_pack::snapshot::ArtifactDsl>::envelope_id(), protocol::semio_format::Component::Pack, 1) { return Err(protocol::PackError::from(invalid("Acoustic logical Pack envelope mismatch"))); }
        let snapshot = Self::__dsl_from_record(&protocol::os_pack::record::decode_document_from_source(&body, &Self::__dsl_spec(), options).map_err(protocol::PackError::from)?.0).map_err(protocol::PackError::from)?;
        snapshot.validated().map_err(protocol::PackError::from)?;
        Ok(snapshot)
    }
}
impl protocol::os_store::serialization::ArtifactStoreSnapshot for AcousticSnapshot {
    fn reference_snapshot_codec() -> Option<protocol::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>> { Some(protocol::os_store::serialization::reference_snapshot_codec::<Self>()) }
}

impl protocol::OpText for AcousticMutation {
    fn print_op(&self) -> String { semio_framework_dsl_record::print(&self.__dsl_to_record(), &Self::__dsl_spec(), semio_framework_dsl_record::JoinMode::Inline) }
    fn parse_op(line: &str) -> Result<Self, TextError> {
        let mutation = Self::__dsl_from_record(&semio_framework_dsl_record::parse_exact(line, &Self::__dsl_spec(), &Default::default())?)?;
        validate_mutation(&mutation).map_err(|error| TextError::from_value_error(error, TextSpan::at(1,1)))?;
        Ok(mutation)
    }
}
impl protocol::OpBinary for AcousticMutation {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> { Ok(protocol::os_pack::pack_rt::encode_pack_value(&self.to_value())) }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        let malformed = |detail:String| protocol::ProtocolError::Malformed { what:"acoustic-mutation", offset:0, detail };
        let value = protocol::os_pack::pack_rt::decode_pack_value(bytes).map_err(|error| malformed(error.to_string()))?;
        Self::from_value(protocol::os_pack::pack_rt::renormalize_whole_number_floats(value)).map_err(|error| malformed(error.to_string()))
    }
}
protocol::original_pack_value_operation_receiving!(AcousticMutation);

impl protocol::DiffText for AcousticDiff {
    fn print_diff(&self) -> String { semio_framework_pack_json::to_json_string(self) }
    fn parse_diff(text: &str) -> Result<Self, TextError> {
        semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| TextError::from_value_error(error, TextSpan::at(1,1)))
    }
}
impl protocol::DiffBinary for AcousticDiff {
    fn encode_diff(&self) -> Result<Vec<u8>, protocol::ProtocolError> { Ok(protocol::pack_rt::encode_wire_value(&self.to_value())) }
    fn decode_diff(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        let malformed = |detail:String| protocol::ProtocolError::Malformed { what:"acoustic-diff", offset:0, detail };
        let value = protocol::pack_rt::decode_wire_value(bytes).map_err(|error| malformed(error.to_string()))?;
        Self::from_value(value).map_err(|error| malformed(error.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_pack::snapshot::{ArtifactDsl, ArtifactPack};

    fn temperature(value: f64) -> DslValue {
        DslValue::object([("type".into(), DslValue::String("setTemperature".into())), ("temperature".into(), DslValue::json_number(value))])
    }

    #[test]
    fn command_json_casing_and_revision_guards() {
        let base = AcousticSnapshot::default();
        let command = AcousticMutation { expected_revision: 0, change: temperature(30.0) };
        let value = command.to_value();
        assert_eq!(value.get("expectedRevision").and_then(DslValue::as_f64), Some(0.0));
        assert!(value.get("expected_revision").is_none());
        assert_eq!(AcousticMutation::from_value(value).unwrap(), command);
        let outcome = <AcousticMutation as ColdMutation<AcousticSnapshot>>::diff(&command, &base);
        assert!(outcome.messages().is_empty());
        assert_eq!(outcome.diff().edits.len(), 1);
        assert_eq!(outcome.diff().edits[0].after.revision, 1);
        let stale = AcousticMutation { expected_revision: 1, change: temperature(30.0) };
        assert!(!<AcousticMutation as ColdMutation<AcousticSnapshot>>::diff(&stale, &base).messages().is_empty());
        let bad = AcousticMutation { expected_revision: 0, change: temperature(51.0) };
        assert!(!<AcousticMutation as ColdMutation<AcousticSnapshot>>::diff(&bad, &base).messages().is_empty());
        let undo = <AcousticMutation as ColdMutation<AcousticSnapshot>>::inverse(&command, &base).unwrap();
        assert_eq!(undo[0].expected_revision, 1);
        assert_eq!(undo[0].change.get("type").and_then(DslValue::as_str), Some("replaceScene"));
    }

    #[test]
    fn snapshot_text_and_pack_round_trip_and_reject_invalid_scene() {
        let base = AcousticSnapshot::default();
        assert_eq!(<AcousticSnapshot as ArtifactDsl>::envelope_id(), "acoustic.room");
        let text = base.print_dsl();
        assert_eq!(AcousticSnapshot::parse_dsl(&text).unwrap(), base);
        let bytes = base.encode_pack_with(&Default::default()).unwrap();
        assert_eq!(AcousticSnapshot::decode_pack_with(&bytes, &Default::default()).unwrap(), base);
        let mut bad = base.clone();
        bad.scene = DslValue::Null;
        assert!(bad.encode_pack_with(&Default::default()).is_err());
        assert!(AcousticSnapshot::from_value(bad.to_value()).is_err());
    }

    #[test]
    fn browser_scene_fixture_round_trips_through_registered_artifact_formats() {
        let fixture: DslValue = semio_framework_pack_json::from_json_str(
            include_str!("../../../../✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic/scene.fixture.json"),
            semio_framework_pack_json::JsonMemberPolicy::Reject,
        ).unwrap();
        let snapshot = AcousticSnapshot { revision: 7, scene: fixture.get("scene").unwrap().clone() };
        let text = snapshot.print_dsl();
        let restored = AcousticSnapshot::parse_dsl(&text).unwrap();
        let pack = restored.encode_pack_with(&Default::default()).unwrap();
        let restored = AcousticSnapshot::decode_pack_with(&pack, &Default::default()).unwrap();
        assert_eq!(restored, snapshot);
        let edit = AcousticMutation { expected_revision: 7, change: temperature(25.0) };
        let applied = <AcousticMutation as ColdMutation<AcousticSnapshot>>::diff(&edit, &restored);
        assert!(applied.messages().is_empty());
        assert_eq!(applied.diff().edits[0].after.revision, 8);
        let stale = AcousticMutation { expected_revision: 6, change: temperature(25.0) };
        assert!(!<AcousticMutation as ColdMutation<AcousticSnapshot>>::diff(&stale, &restored).messages().is_empty());
    }
}
