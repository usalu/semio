//! 🎚️ Persisted local configuration for one playback window.

use super::*;

use semio_framework_value_derive::{FromValue, ToValue};

/// 🎯️ The source and listener for one playback window.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_dsl_record_derive::DslReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct PlaybackSelection { pub source_id: String, pub receiver_id: String }
impl Default for PlaybackSelection { fn default() -> Self { Self { source_id:String::new(), receiver_id:String::new() } } }
impl PlaybackSelection {
    pub fn valid(&self) -> bool { self.source_id.chars().count() <= 128 && self.receiver_id.chars().count() <= 128 }
    pub fn changed(&self, field: &str, value: &str) -> Option<Self> {
        let mut next = self.clone();
        match field {
            "sourceId" => next.source_id = value.to_owned(),
            "receiverId" => next.receiver_id = value.to_owned(),
            _ => return None,
        }
        next.valid().then_some(next)
    }
}

#[derive(semio_framework_dsl_record_derive::DslRecord, Clone, Debug, PartialEq, ToValue, FromValue, semio_os_kernel::DslArtifact, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslReceiving)]
#[value(rename_all = "camelCase")]
#[dsl(layout = "lines")]
#[artifact(id = "s.acoustic.playback-window", extension = "acousticplaybackwindowcfg")]
pub struct PlaybackWindowConfig {
    pub selection: PlaybackSelection,
}
impl Default for PlaybackWindowConfig { fn default() -> Self { Self { selection: PlaybackSelection::default() } } }

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "kebab-case")]
pub enum PlaybackWindowConfigMutation { SetSelection { selection: PlaybackSelection } }
impl protocol::Mutation<PlaybackWindowConfig> for PlaybackWindowConfigMutation {
    type Diff = PlaybackWindowConfigDiff;
    const DESCRIPTORS: &'static [protocol::MutationLeafDescriptor] = &[protocol::MutationLeafDescriptor { schema_version: 1, owner: "s.acoustic.playback-window", semantic_kind: "set-selection", display_name: "Set Acoustic Playback Selection", emoji: "🎚️", aggregate_variant: "SetSelection", payload_schema: "acoustic.playback-window", text_opcode: None, binary_tag: None, invertibility: protocol::MutationInvertibility::ExplicitMutation, diff_participation: protocol::MutationDiffParticipation::Detect, outcome_classes: &[protocol::MutationOutcomeClass::Applied], composition: protocol::MutationComposition::Atomic, required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema] }];
    fn descriptor(&self) -> &'static protocol::MutationLeafDescriptor { &Self::DESCRIPTORS[0] }
}

impl protocol::ColdMutation<PlaybackWindowConfig> for PlaybackWindowConfigMutation {
    type ReferenceDiff = PlaybackWindowConfigDiff;
    fn diff(&self, base: &PlaybackWindowConfig) -> protocol::MutationOutcome<Self::ReferenceDiff> {
        match self {
            Self::SetSelection { selection } => {
                if !selection.valid() { return protocol::MutationOutcome::error("acoustic.playback.invalid-selection", "Invalid playback selection.", vec!["selection".into()]); }
                let diff = PlaybackWindowConfigDiff { selection: (&base.selection != selection).then(|| selection.clone()), ..Default::default() };
                match protocol::DiffAlgebra::<PlaybackWindowConfig>::is_empty(&diff) {
                    true => protocol::MutationOutcome::empty().warning("mutation.no-op", "Playback selection is unchanged."),
                    false => protocol::MutationOutcome::new(diff),
                }
            }
        }
    }
    fn inverse(&self, base: &PlaybackWindowConfig) -> Result<Vec<Self>, semio_framework_value::ValueError> {
    Ok(vec![Self::SetSelection { selection: base.selection.clone() }])
}
}
/// 📜️ Record-backed text form — the derived `__dsl_spec` grammar inside this window kind's semio
/// text envelope, the same shape every sibling window config prints.
impl pack::snapshot::ArtifactDsl for PlaybackWindowConfig {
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
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Dsl, 1).expect("valid Acoustic playback window envelope");
        store::semio_format::wrap_text(&envelope, &body)
    }
}
/// 🎒️ Record-backed pack form. `record_spec` is what the retained window-config loader reads to
/// decode a mounted pack field-by-field; returning `None` here would fail every retained load of
/// this window kind with `WindowConfigPackLoadDiagnostic::TypedState`.
impl pack::snapshot::ArtifactPack for PlaybackWindowConfig {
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
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for PlaybackWindowConfig {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}
impl store::os_store::codec_registry::native_snapshot::OriginalArtifactPackReceiving for PlaybackWindowConfig {
    type Receiving = store::os_store::codec_registry::native_snapshot::OriginalSnapshotRecordReceiving<Self>;
    fn original_pack_birth_demand() -> semio_framework_value::RetirementDemand { semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Self::Receiving>(), depth: 1, ..Default::default() } }
    fn admit_original_pack(source: &[u8], limits: protocol::PackLimits, native: &semio_framework_value::NativeDecodeControl<'_>, grant: semio_framework_value::RetainedCloneGrant) -> Result<Option<(Self::Receiving, semio_framework_value::RetainedCloneProgress)>, semio_framework_value::ValueError> {
        Self::Receiving::admit(source, <Self as pack::snapshot::ArtifactDsl>::envelope_id(), limits, native, grant)
    }
}
impl store::ConfigRecord for PlaybackWindowConfig {}
impl protocol::OpText for PlaybackWindowConfigMutation { fn print_op(&self) -> String { semio_framework_pack_json::to_json_string(self) } fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> { semio_framework_pack_json::from_json_str(line, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| semio_framework_diagnostic::TextError::from_value_error(error, semio_framework_diagnostic::TextSpan::at(1, 1))) } }
impl protocol::OpBinary for PlaybackWindowConfigMutation { fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> { Ok(protocol::os_pack::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(self))) } fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> { let value = protocol::os_pack::pack_rt::decode_wire_value(bytes).map_err(|error| protocol::ProtocolError::Malformed { what: "window config operation", offset: 0, detail: error.to_string() })?; semio_framework_value::FromValue::from_value(value).map_err(|error: semio_framework_value::ValueError| protocol::ProtocolError::Malformed { what: "window config operation", offset: 0, detail: error.to_string() }) } }
impl store::os_store::ArtifactOperationTargets for PlaybackWindowConfigMutation {
    fn len(&self) -> usize { 1 }
    fn segment_len(&self, index: usize) -> Result<usize, semio_framework_value::ValueError> {
        if index == 0 { Ok(b"selection".len()) } else { Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "Window target ordinal is absent")) }
    }
    fn read_segment(&self, index: usize, offset: usize, output: &mut [u8]) -> Result<usize, semio_framework_value::ValueError> {
        let target = b"selection";
        if index != 0 || offset > target.len() { return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "Window target ordinal is absent")); }
        let source = &target[offset..]; let count = source.len().min(output.len()); output[..count].copy_from_slice(&source[..count]); Ok(count)
    }
}
semio_os_kernel::original_pack_value_operation_receiving!(PlaybackWindowConfigMutation, raw);
impl semio_plugin::app::WindowConfigApplyMutation<PlaybackWindowConfig> for PlaybackWindowConfigMutation {
    fn exchange(self, post: &mut PlaybackWindowConfig) -> Result<Self, (semio_framework_value::ValueError, Self)> {
        Ok(match self {
            Self::SetSelection { selection } => {
                if !selection.valid() { return Err((semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "invalid playback selection"), Self::SetSelection { selection })); }
                Self::SetSelection { selection: std::mem::replace(&mut post.selection, selection) }
            },
        })
    }
}

pub struct PlaybackWindowConfigOwner;
impl semio_plugin::WindowConfigOwner for PlaybackWindowConfigOwner {
    fn initial_state_demands()->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{Ok(semio_framework_value::RetirementDemand{copy_bytes:2*std::mem::size_of::<Self::State>(),depth:1,..Default::default()})}
    fn initial_state(grant:semio_framework_value::RetainedCloneGrant)->Result<(Self::State,semio_framework_value::RetainedCloneProgress),semio_framework_value::ValueError>{let d=Self::initial_state_demands()?;if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,d){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original window config birth is not funded"))}Ok((Self::State::default(),semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))}
    fn initial_state_pack_source(state:&Self::State)->Result<(&dyn semio_framework_dsl_record::native_encoding::FieldProjectionSource,semio_framework_dsl_record::BorrowedRecordSpec),semio_framework_value::ValueError>{Ok((state,<Self::State as semio_framework_dsl_record::BorrowedDslRecord>::RECORD))}
    const WINDOW_KIND_ID: &'static str = semio_plugin::app::MediaWindowKit::KIND_ID; const SCHEMA: &'static str = "acoustic.playback-window"; const MAXIMUM_PUBLICATION_BYTES: usize = 65_536; type State = PlaybackWindowConfig; type Mutation = PlaybackWindowConfigMutation;
    type Edit = semio_plugin::app::WindowConfigApplyEdit<PlaybackWindowConfig, PlaybackWindowConfigMutation>;
    const MAXIMUM_PREPARATION_DEPTH: usize = 64;
    fn build_retained_edit() -> std::sync::Arc<Self::Edit> { std::sync::Arc::new(semio_plugin::app::WindowConfigApplyEdit::new()) }
    fn preparation_source_birth() -> semio_framework_value::retained_clone::RetainedCloneBirthDemand { semio_plugin::bounded_window_config_preparation_source_birth::<Self>() }
    fn build_store_owners(grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::State, Self::Mutation>, semio_framework_value::retained_clone::RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::State, Self::Mutation>> { semio_plugin::bounded_window_config_store_owners::<Self>(grant) }
    fn build_one_item_preparation_factory() -> std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::State, Self::Mutation>> { semio_plugin::bounded_window_config_preparation_factory::<Self>() }
    fn native_pair_demands() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { Ok(semio_plugin::window_config_native_pair_demands::<Self::State>()) }

    fn admit_native_pair(pack: &[u8], spr: &[u8], pack_limits: protocol::PackLimits, history_limits: store::os_store::codec_registry::native_snapshot::OriginalArtifactHistoryReadLimits, native: &mut semio_framework_value::NativeDecodeControl<'_>, grant: semio_framework_value::RetainedCloneGrant, output: &mut Option<Box<dyn semio_plugin::WindowConfigNativePairReceiving<Self::State>>>) -> Result<semio_framework_value::RetainedCloneProgress, store::os_store::codec_registry::native_snapshot::OriginalArtifactPairFailure> {
        semio_plugin::admit_window_config_native_pair::<Self::State>(pack, spr, pack_limits, history_limits, native, grant, output)
    }

    fn native_operation_wire() -> store::os_store::ArtifactOperationWire<Self::Mutation> {
        store::os_store::original_edit::with_original_edit_message(store::os_store::ArtifactOperationWire::canonical().with_original_wire_value_receiving().with_original_target(|operation| Some(operation)))
    }

    fn store_disposer_birth() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { semio_plugin::bounded_window_config_store_disposer_birth::<Self>() }
    fn build_store_disposer() -> Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ConfigStore<Self::State, Self::Mutation>>> { semio_plugin::bounded_window_config_store_disposer::<Self>() }
}
pub fn current<C>(view: &semio_plugin::ConfigView<'_, C>) -> PlaybackWindowConfig { view.window::<PlaybackWindowConfigOwner>().cloned().unwrap_or_default() }
pub fn from_snapshot(snapshot: Option<&semio_plugin::WindowConfigSnapshot>) -> PlaybackWindowConfig { snapshot.and_then(|snapshot| snapshot.get::<PlaybackWindowConfigOwner>()).cloned().unwrap_or_default() }
pub fn target(view: &semio_plugin::ViewModel) -> Result<&str, semio_plugin::Fault> {
    let id = view.window_id.as_deref().ok_or_else(|| semio_plugin::Fault::from("acoustic.playback-window-required"))?;
    let kind = view.window_instances.iter().find(|window| window.id == id).map(|window| window.window_kind_id.as_str())
        .ok_or_else(|| semio_plugin::Fault::from("acoustic.playback-window-stale"))?;
    if kind != semio_plugin::app::MediaWindowKit::KIND_ID { return Err(semio_plugin::Fault::from("acoustic.playback-window-kind-required")); }
    Ok(id)
}
pub fn addressed(view: &semio_plugin::ViewModel, selection: PlaybackSelection) -> Result<semio_plugin::WindowConfigMutation, semio_plugin::Fault> {
    Ok(semio_plugin::WindowConfigMutation::of::<PlaybackWindowConfigOwner>(target(view)?, PlaybackWindowConfigMutation::SetSelection { selection }))
}

//#region 🔺️Diff
/// 🔺️ Sparse field delta for the window configuration; an absent field is untouched.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase", default)]
pub struct PlaybackWindowConfigDiff {
    pub selection: Option<PlaybackSelection>,
}

impl protocol::MutationDiff<PlaybackWindowConfig> for PlaybackWindowConfigDiff {}

impl protocol::ColdMutationDiff<PlaybackWindowConfig> for PlaybackWindowConfigDiff {
    fn absorb(&mut self, other: Self) {
        if other.selection.is_some() {
            self.selection = other.selection;
        }
    }

    fn apply(&self, unpublished: &mut PlaybackWindowConfig, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let base = &*unpublished;
        let mut next = base.clone();
        if let Some(selection) = &self.selection {
            next.selection = selection.clone();
        }
        *unpublished = next;
        Ok(())
    }
}

impl protocol::DiffAlgebra<PlaybackWindowConfig> for PlaybackWindowConfigDiff {
    fn is_empty(&self) -> bool {
        self == &Self::default()
    }
}

impl protocol::ColdDiffAlgebra<PlaybackWindowConfig> for PlaybackWindowConfigDiff {
    fn inverse(&self, base: &PlaybackWindowConfig) -> Self {
        Self {
            selection: self.selection.as_ref().map(|_| base.selection.clone()),
        }
    }
}
//#endregion 🔺️Diff


/// 🧭️ Resolves persisted IDs against exactly the supplied room snapshot.
pub fn ordinals(snapshot: &AcousticSnapshot, selection: &PlaybackSelection) -> Option<(u16, u16)> {
    fn index(scene: &DslValue, collection: &str, id: &str) -> Option<u16> {
        let points = scene.get(collection)?.as_array()?;
        let index = if id.is_empty() { if points.is_empty() { return None; } 0 } else { points.iter().position(|point| point.get("id").and_then(DslValue::as_str) == Some(id))? };
        u16::try_from(index).ok()
    }
    if !selection.valid() { return None; }
    Some((index(&snapshot.scene, "sources", &selection.source_id)?, index(&snapshot.scene, "receivers", &selection.receiver_id)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selection_fixture_validates_bounds_and_resolves_current_snapshot() {
        let fixture: DslValue = semio_framework_pack_json::from_json_str(include_str!("../../../../✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic/native-playback-preferences.fixture.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        for case in fixture.get("cases").unwrap().as_array().unwrap() {
            let selection: PlaybackSelection = semio_framework_value::FromValue::from_value(case.get("selection").unwrap().clone()).unwrap();
            let snapshot = AcousticSnapshot { revision: 7, scene: fixture.get("scene").unwrap().clone() };
            let actual = ordinals(&snapshot, &selection).map(|(source, receiver)| vec![source as u64, receiver as u64]);
            let expected = case.get("ordinals").unwrap().as_array().map(|values| values.iter().map(|value| value.as_f64().unwrap() as u64).collect::<Vec<_>>());
            assert_eq!(actual, expected);
        }
        assert!(PlaybackSelection::default().changed("sourceId", &"x".repeat(129)).is_none());
        assert!(PlaybackSelection::default().changed("unknown", "x").is_none());
    }
}
