//! 🎚️ Persisted local configuration for one exact Sequence graph window.

use crate::SequenceCamera;
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(semio_framework_dsl_record_derive::DslRecord, Clone, Debug, PartialEq, ToValue, FromValue, semio_os_kernel::DslArtifact, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase")]
#[dsl(layout = "lines")]
#[artifact(id = "s.sequence.sequence.mainwindowconfig", extension = "sequencemainwindowcfg")]
pub struct SequenceMainWindowConfig {
    pub orientation: String,
    #[dsl(block)]
    pub camera: SequenceCamera,
}

impl Default for SequenceMainWindowConfig {
    fn default() -> Self { Self { orientation: "leftRight".into(), camera: SequenceCamera::default() } }
}





/// 📜️ Record-backed text form — the derived `__dsl_spec` grammar inside this window kind's semio
/// text envelope, the same shape every sibling window config prints.
impl pack::snapshot::ArtifactDsl for SequenceMainWindowConfig {
    const EXTENSION: &'static str = Self::__DSL_EXTENSION;
    fn envelope_id() -> &'static str {
        Self::__DSL_ENVELOPE_ID
    }
    fn parse_dsl(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let body = store::semio_format::split_text_preamble(text).map_or(text, |(_, body)| body);
        let record = semio_framework_dsl_record::parse(body, &Self::__dsl_spec(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Document })?;
        Self::__dsl_from_record(&record)
    }
    fn print_dsl(&self) -> String {
        let body = semio_framework_dsl_record::print(&self.__dsl_to_record(), &Self::__dsl_spec(), semio_framework_dsl_record::JoinMode::Document);
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Dsl, 1).expect("valid Sequence window envelope");
        store::semio_format::wrap_text(&envelope, &body)
    }
}

/// 🎒️ Record-backed pack form. `record_spec` is what the retained window-config loader reads to
/// decode a mounted pack field-by-field; returning `None` here would fail every retained load of
/// this window kind with `WindowConfigPackLoadDiagnostic::TypedState`.
impl pack::snapshot::ArtifactPack for SequenceMainWindowConfig {
    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        let body = store::pack_rt::encode_document(&Self::__dsl_spec(), &self.__dsl_to_record(), options)?;
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1).map_err(|error| store::PackError::from(error.into_value_error()))?;
        Ok(store::semio_format::wrap_binary(&envelope, &body))
    }
    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, body) = store::semio_format::unwrap_binary(bytes).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _) = store::pack_rt::decode_document(&body, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, body) = store::semio_format::unwrap_binary_source(source).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _) = store::pack_rt::decode_document_from_source(&body, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> {
        Some(Self::__dsl_spec())
    }
}
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for SequenceMainWindowConfig {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}

semio_os_kernel::config_diff! {
    record: SequenceMainWindowConfig,
    diff: SequenceMainWindowConfigDiff,
    fields: {
        orientation: String,
        camera: SequenceCamera,
    },
}

/// 🎚️ The field-set mutations of [`SequenceMainWindowConfig`]: exactly one field each.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", content = "value", rename_all = "kebab-case")]
pub enum SequenceMainWindowConfigMutation {
    SetOrientation(String),
    SetCamera(SequenceCamera),
}

impl SequenceMainWindowConfigMutation {
    /// 🎚️ The set mutations that turn `base` into `next`: one per field where they differ, in field order.
    pub fn setting(base: &SequenceMainWindowConfig, next: &SequenceMainWindowConfig) -> Vec<Self> {
        let mut mutations = Vec::new();
        if base.orientation != next.orientation {
            mutations.push(Self::SetOrientation(next.orientation.clone()));
        }
        if base.camera != next.camera {
            mutations.push(Self::SetCamera(next.camera.clone()));
        }
        mutations
    }
}

impl protocol::Mutation<SequenceMainWindowConfig> for SequenceMainWindowConfigMutation {
    type Diff = SequenceMainWindowConfigDiff;
    const DESCRIPTORS: &'static [protocol::MutationLeafDescriptor] = &[
        protocol::MutationLeafDescriptor {
            schema_version: 1,
            owner: "✏️s/🔌️plugins/🎬️sequence/🗿️artifacts/🎬️sequence/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📽️main/set-orientation",
            semantic_kind: "set-orientation",
            display_name: "set-orientation",
            emoji: "🎚️",
            aggregate_variant: "SetOrientation",
            payload_schema: "sequence.mainwindowconfig",
            text_opcode: None,
            binary_tag: None,
            invertibility: protocol::MutationInvertibility::ExplicitMutation,
            diff_participation: protocol::MutationDiffParticipation::Detect,
            outcome_classes: &[protocol::MutationOutcomeClass::Applied],
            composition: protocol::MutationComposition::Atomic,
            required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],
        },
        protocol::MutationLeafDescriptor {
            schema_version: 1,
            owner: "✏️s/🔌️plugins/🎬️sequence/🗿️artifacts/🎬️sequence/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📽️main/set-camera",
            semantic_kind: "set-camera",
            display_name: "set-camera",
            emoji: "🎚️",
            aggregate_variant: "SetCamera",
            payload_schema: "sequence.mainwindowconfig",
            text_opcode: None,
            binary_tag: None,
            invertibility: protocol::MutationInvertibility::ExplicitMutation,
            diff_participation: protocol::MutationDiffParticipation::Detect,
            outcome_classes: &[protocol::MutationOutcomeClass::Applied],
            composition: protocol::MutationComposition::Atomic,
            required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],
        },
    ];
    fn descriptor(&self) -> &'static protocol::MutationLeafDescriptor {
        match self {
            Self::SetOrientation(_) => &Self::DESCRIPTORS[0],
            Self::SetCamera(_) => &Self::DESCRIPTORS[1],
        }
    }
}

impl protocol::ColdMutation<SequenceMainWindowConfig> for SequenceMainWindowConfigMutation {
    type ReferenceDiff = SequenceMainWindowConfigDiff;
    fn diff(&self, base: &SequenceMainWindowConfig) -> protocol::MutationOutcome<Self::ReferenceDiff> {
        match self {
            Self::SetOrientation(orientation) if base.orientation == *orientation => protocol::MutationOutcome::empty(),
            Self::SetOrientation(orientation) => protocol::MutationOutcome::new(SequenceMainWindowConfigDiff { orientation: Some(orientation.clone()), ..Default::default() }),
            Self::SetCamera(camera) if base.camera == *camera => protocol::MutationOutcome::empty(),
            Self::SetCamera(camera) => protocol::MutationOutcome::new(SequenceMainWindowConfigDiff { camera: Some(camera.clone()), ..Default::default() }),
        }
    }
    fn inverse(&self, base: &SequenceMainWindowConfig) -> Result<Vec<Self>, semio_framework_value::ValueError> {
        Ok(vec![match self {
            Self::SetOrientation(_) => Self::SetOrientation(base.orientation.clone()),
            Self::SetCamera(_) => Self::SetCamera(base.camera.clone()),
        }])
    }
}

impl store::snapshot_clone_preparation::ConfigApplyMutation<SequenceMainWindowConfig> for SequenceMainWindowConfigMutation {
    fn exchange(self, post: &mut SequenceMainWindowConfig) -> Result<Self, (semio_framework_value::ValueError, Self)> {
        Ok(match self {
            Self::SetOrientation(orientation) => Self::SetOrientation(std::mem::replace(&mut post.orientation, orientation)),
            Self::SetCamera(camera) => Self::SetCamera(std::mem::replace(&mut post.camera, camera)),
        })
    }
    fn payload_bytes(&self) -> usize {
        match self {
            Self::SetOrientation(orientation) => orientation.len(),
            Self::SetCamera(_) => 0,
        }
    }
}

impl protocol::OpText for SequenceMainWindowConfigMutation {
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        semio_framework_pack_json::from_json_str(line, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| semio_framework_diagnostic::TextError::from_value_error(error, semio_framework_diagnostic::TextSpan::at(1, 1)))
    }
    fn print_op(&self) -> String {
        semio_framework_pack_json::to_json_string(self)
    }
}

impl protocol::OpBinary for SequenceMainWindowConfigMutation {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(protocol::OpText::print_op(self).into_bytes())
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        let text = std::str::from_utf8(bytes).map_err(|error| protocol::ProtocolError::Pack(store::PackError::from(semio_framework_value::ValueError::from(error))))?;
        semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| protocol::ProtocolError::Pack(store::PackError::from(error)))
    }
}

semio_os_kernel::original_decoded_operation_receiving!(SequenceMainWindowConfigMutation);
semio_os_kernel::artifact_persisted_encoded_binary_operation!(SequenceMainWindowConfigMutation);

pub struct SequenceMainWindowConfigOwner;

impl semio_plugin::WindowConfigOwner for SequenceMainWindowConfigOwner {
    fn initial_state_demands()->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{Ok(semio_framework_value::RetirementDemand{copy_bytes:2*std::mem::size_of::<Self::State>(),depth:1,..Default::default()})}
    fn initial_state(grant:semio_framework_value::RetainedCloneGrant)->Result<(Self::State,semio_framework_value::RetainedCloneProgress),semio_framework_value::ValueError>{let d=Self::initial_state_demands()?;if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,d){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original window config birth is not funded"))}Ok((Self::State::default(),semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))}
    fn initial_state_pack_source(state:&Self::State)->Result<(&dyn semio_framework_dsl_record::native_encoding::FieldProjectionSource,semio_framework_dsl_record::BorrowedRecordSpec),semio_framework_value::ValueError>{Ok((state,<Self::State as semio_framework_dsl_record::BorrowedDslRecord>::RECORD))}
    const WINDOW_KIND_ID: &'static str = super::SEQUENCE_PLAY_WINDOW_MAIN;
    const SCHEMA: &'static str = "sequence.mainwindowconfig";
    const MAXIMUM_PUBLICATION_BYTES: usize = 65_536;
    type State = SequenceMainWindowConfig;
    type Mutation = SequenceMainWindowConfigMutation;
    type Edit = store::snapshot_clone_preparation::ConfigApplyEdit<SequenceMainWindowConfig, SequenceMainWindowConfigMutation>;
    const MAXIMUM_PREPARATION_DEPTH: usize = 64;
    fn build_retained_edit() -> std::sync::Arc<Self::Edit> {
        std::sync::Arc::new(store::snapshot_clone_preparation::ConfigApplyEdit::new())
    }
    fn preparation_source_birth() -> semio_framework_value::retained_clone::RetainedCloneBirthDemand { semio_plugin::bounded_window_config_preparation_source_birth::<Self>() }
    fn build_store_owners(grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::State, Self::Mutation>, semio_framework_value::retained_clone::RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::State, Self::Mutation>> { semio_plugin::bounded_window_config_store_owners::<Self>(grant) }
    fn build_one_item_preparation_factory() -> std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::State, Self::Mutation>> { semio_plugin::bounded_window_config_preparation_factory::<Self>() }
    fn build_store_disposer() -> Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ConfigStore<Self::State, Self::Mutation>>> { semio_plugin::bounded_window_config_store_disposer::<Self>() }
}

pub fn current<C>(view: &semio_plugin::ConfigView<'_, C>) -> SequenceMainWindowConfig {
    view.window::<SequenceMainWindowConfigOwner>().cloned().unwrap_or_default()
}

pub fn from_snapshot(snapshot: Option<&semio_plugin::WindowConfigSnapshot>) -> SequenceMainWindowConfig {
    snapshot.and_then(|snapshot| snapshot.get::<SequenceMainWindowConfigOwner>()).cloned().unwrap_or_default()
}

pub fn addressed(view: &semio_plugin::ViewModel, base: &SequenceMainWindowConfig, config: SequenceMainWindowConfig) -> Result<Vec<semio_plugin::WindowConfigMutation>, semio_plugin::Fault> {
    let id = view.window_id.as_deref().ok_or_else(|| crate::editor::sequence::editor_vocabulary::sequence_fault("sequence.window.unavailable", "sequence-main-window-required"))?;
    let kind = view.window_instances.iter().find(|window| window.id == id).map(|window| window.window_kind_id.as_str()).ok_or_else(|| crate::editor::sequence::editor_vocabulary::sequence_fault("sequence.window.unavailable", "sequence-window-stale"))?;
    if kind != super::SEQUENCE_PLAY_WINDOW_MAIN {
        return Err(crate::editor::sequence::editor_vocabulary::sequence_fault("sequence.window.unavailable", "sequence-main-window-kind-required"));
    }
    Ok(SequenceMainWindowConfigMutation::setting(base, &config).into_iter().map(|mutation| semio_plugin::WindowConfigMutation::of::<SequenceMainWindowConfigOwner>(id, mutation)).collect())
}

#[cfg(test)]
#[path = "🧪️tests/🔬️window/🦀️.rs"]
mod tests;
