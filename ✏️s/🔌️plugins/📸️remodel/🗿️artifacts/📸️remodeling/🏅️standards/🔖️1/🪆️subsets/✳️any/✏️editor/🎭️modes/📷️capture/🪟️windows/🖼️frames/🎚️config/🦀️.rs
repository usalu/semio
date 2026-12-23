//! 🎚️ Persisted local configuration for one exact Remodeling Frames window.

use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct RemodelingFrameCursor {
    pub stream_id: Option<String>,
    pub frame_index: u32,
}

#[derive(semio_framework_dsl_record_derive::DslRecord, Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_os_kernel::DslArtifact, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslReceiving)]
#[value(rename_all = "camelCase")]
#[dsl(layout = "lines")]
#[artifact(id = "s.remodel.remodeling.frameswindowconfig", extension = "remodelingframeswindowcfg")]
pub struct RemodelingFramesWindowConfig {
    #[dsl(block)]
    pub frame_cursor: RemodelingFrameCursor,
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "kebab-case")]
pub enum RemodelingFramesWindowConfigMutation { SetFrameCursor { frame_cursor: RemodelingFrameCursor } }

impl protocol::Mutation<RemodelingFramesWindowConfig> for RemodelingFramesWindowConfigMutation {
    type Diff = RemodelingFramesWindowConfigDiff;
    const DESCRIPTORS: &'static [protocol::MutationLeafDescriptor] = &[protocol::MutationLeafDescriptor {
        schema_version: 1, owner: "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/📷️capture/🪟️windows/🖼️frames/🎚️config", semantic_kind: "set-frame-cursor", display_name: "Set Remodeling Frames Window Frame Cursor", emoji: "🎚️", aggregate_variant: "SetFrameCursor", payload_schema: "remodeling.frameswindowconfig", text_opcode: None, binary_tag: None, invertibility: protocol::MutationInvertibility::ExplicitMutation, diff_participation: protocol::MutationDiffParticipation::Detect, outcome_classes: &[protocol::MutationOutcomeClass::Applied], composition: protocol::MutationComposition::Atomic, required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],
    }];
    fn descriptor(&self) -> &'static protocol::MutationLeafDescriptor { &Self::DESCRIPTORS[0] }
}

impl protocol::ColdMutation<RemodelingFramesWindowConfig> for RemodelingFramesWindowConfigMutation {
    type ReferenceDiff = RemodelingFramesWindowConfigDiff;
    fn diff(&self, base: &RemodelingFramesWindowConfig) -> protocol::MutationOutcome<Self::ReferenceDiff> {
        match self {
            Self::SetFrameCursor { frame_cursor } => {
                let diff = RemodelingFramesWindowConfigDiff { frame_cursor: (&base.frame_cursor != frame_cursor).then(|| frame_cursor.clone()), ..Default::default() };
                match protocol::DiffAlgebra::<RemodelingFramesWindowConfig>::is_empty(&diff) {
                    true => protocol::MutationOutcome::empty().warning("mutation.no-op", "Frame cursor is unchanged."),
                    false => protocol::MutationOutcome::new(diff),
                }
            }
        }
    }
    fn inverse(&self, base: &RemodelingFramesWindowConfig) -> Result<Vec<Self>, semio_framework_value::ValueError> {
    Ok(vec![Self::SetFrameCursor { frame_cursor: base.frame_cursor.clone() }])
}
}

macro_rules! impl_codecs { () => {
    /// 📜️ Record-backed text form — the derived `__dsl_spec` grammar inside this window kind's semio
/// text envelope, the same shape every sibling window config prints.
impl pack::snapshot::ArtifactDsl for RemodelingFramesWindowConfig {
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
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Dsl, 1).expect("valid Remodeling frames window envelope");
        store::semio_format::wrap_text(&envelope, &body)
    }
}
    /// 🎒️ Record-backed pack form. `record_spec` is what the retained window-config loader reads to
/// decode a mounted pack field-by-field; returning `None` here would fail every retained load of
/// this window kind with `WindowConfigPackLoadDiagnostic::TypedState`.
impl pack::snapshot::ArtifactPack for RemodelingFramesWindowConfig {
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
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for RemodelingFramesWindowConfig {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}
} }
impl_codecs!();
impl store::os_store::codec_registry::native_snapshot::OriginalArtifactPackReceiving for RemodelingFramesWindowConfig {
    type Receiving = store::os_store::codec_registry::native_snapshot::OriginalSnapshotRecordReceiving<Self>;
    fn original_pack_birth_demand() -> semio_framework_value::RetirementDemand { semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Self::Receiving>(), depth: 1, ..Default::default() } }
    fn admit_original_pack(source: &[u8], limits: protocol::PackLimits, native: &semio_framework_value::NativeDecodeControl<'_>, grant: semio_framework_value::RetainedCloneGrant) -> Result<Option<(Self::Receiving, semio_framework_value::RetainedCloneProgress)>, semio_framework_value::ValueError> {
        Self::Receiving::admit(source, <Self as pack::snapshot::ArtifactDsl>::envelope_id(), limits, native, grant)
    }
}
impl store::ConfigRecord for RemodelingFramesWindowConfig {}
impl protocol::OpText for RemodelingFramesWindowConfigMutation { fn print_op(&self) -> String { semio_framework_pack_json::to_json_string(self) } fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> { semio_framework_pack_json::from_json_str(line, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| semio_framework_diagnostic::TextError::from_value_error(error, semio_framework_diagnostic::TextSpan::at(1, 1))) } }
impl protocol::OpBinary for RemodelingFramesWindowConfigMutation { fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> { Ok(protocol::os_pack::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(self))) } fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> { let value = protocol::os_pack::pack_rt::decode_wire_value(bytes).map_err(|error| protocol::ProtocolError::Malformed { what: "window config operation", offset: 0, detail: error.to_string() })?; semio_framework_value::FromValue::from_value(value).map_err(|error: semio_framework_value::ValueError| protocol::ProtocolError::Malformed { what: "window config operation", offset: 0, detail: error.to_string() }) } }
impl store::os_store::ArtifactOperationTargets for RemodelingFramesWindowConfigMutation {
    fn len(&self) -> usize { 1 }
    fn segment_len(&self, index: usize) -> Result<usize, semio_framework_value::ValueError> {
        if index == 0 { Ok(b"frameCursor".len()) } else { Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "Window target ordinal is absent")) }
    }
    fn read_segment(&self, index: usize, offset: usize, output: &mut [u8]) -> Result<usize, semio_framework_value::ValueError> {
        let target = b"frameCursor";
        if index != 0 || offset > target.len() { return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "Window target ordinal is absent")); }
        let source = &target[offset..]; let count = source.len().min(output.len()); output[..count].copy_from_slice(&source[..count]); Ok(count)
    }
}
semio_os_kernel::original_pack_value_operation_receiving!(RemodelingFramesWindowConfigMutation, raw);

impl semio_plugin::app::WindowConfigApplyMutation<RemodelingFramesWindowConfig> for RemodelingFramesWindowConfigMutation {
    fn exchange(self, post: &mut RemodelingFramesWindowConfig) -> Result<Self, (semio_framework_value::ValueError, Self)> {
        Ok(match self {
            Self::SetFrameCursor { frame_cursor } => Self::SetFrameCursor { frame_cursor: std::mem::replace(&mut post.frame_cursor, frame_cursor) },
        })
    }
}

pub struct RemodelingFramesWindowConfigOwner;
impl semio_plugin::WindowConfigOwner for RemodelingFramesWindowConfigOwner {
    fn initial_state_demands()->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{Ok(semio_framework_value::RetirementDemand{copy_bytes:2*std::mem::size_of::<Self::State>(),depth:1,..Default::default()})}
    fn initial_state(grant:semio_framework_value::RetainedCloneGrant)->Result<(Self::State,semio_framework_value::RetainedCloneProgress),semio_framework_value::ValueError>{let d=Self::initial_state_demands()?;if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,d){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original window config birth is not funded"))}Ok((Self::State::default(),semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))}
    fn initial_state_pack_source(state:&Self::State)->Result<(&dyn semio_framework_dsl_record::native_encoding::FieldProjectionSource,semio_framework_dsl_record::BorrowedRecordSpec),semio_framework_value::ValueError>{Ok((state,<Self::State as semio_framework_dsl_record::BorrowedDslRecord>::RECORD))}
    const WINDOW_KIND_ID: &'static str = super::REMODELING_PLAY_WINDOW_FRAMES; const SCHEMA: &'static str = "remodeling.frameswindowconfig"; const MAXIMUM_PUBLICATION_BYTES: usize = 65_536;
    type State = RemodelingFramesWindowConfig; type Mutation = RemodelingFramesWindowConfigMutation;
    type Edit = semio_plugin::app::WindowConfigApplyEdit<RemodelingFramesWindowConfig, RemodelingFramesWindowConfigMutation>;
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
pub fn current<C>(view: &semio_plugin::ConfigView<'_, C>) -> RemodelingFramesWindowConfig { view.window::<RemodelingFramesWindowConfigOwner>().cloned().unwrap_or_default() }
pub fn from_snapshot(snapshot: Option<&semio_plugin::WindowConfigSnapshot>) -> RemodelingFramesWindowConfig { snapshot.and_then(|snapshot| snapshot.get::<RemodelingFramesWindowConfigOwner>()).cloned().unwrap_or_default() }
/// 🪟️ The write of `config` into the Frames window `id`.
pub fn addressed_window(id: &str, config: RemodelingFramesWindowConfig) -> semio_plugin::WindowConfigMutation { semio_plugin::WindowConfigMutation::of::<RemodelingFramesWindowConfigOwner>(id, RemodelingFramesWindowConfigMutation::SetFrameCursor { frame_cursor: config.frame_cursor }) }
pub fn addressed(view: &semio_plugin::ViewModel, config: RemodelingFramesWindowConfig) -> Result<semio_plugin::WindowConfigMutation, semio_plugin::Fault> { let id = view.window_id.as_deref().ok_or_else(|| semio_plugin::Fault::from("remodeling-frames-window-required"))?; let kind = view.window_instances.iter().find(|window| window.id == id).map(|window| window.window_kind_id.as_str()).ok_or_else(|| semio_plugin::Fault::from("remodeling-window-stale"))?; if kind != super::REMODELING_PLAY_WINDOW_FRAMES { return Err(semio_plugin::Fault::from("remodeling-frames-window-kind-required")); } Ok(semio_plugin::WindowConfigMutation::of::<RemodelingFramesWindowConfigOwner>(id, RemodelingFramesWindowConfigMutation::SetFrameCursor { frame_cursor: config.frame_cursor })) }

//#region 🔺️Diff
/// 🔺️ Sparse field delta for the window configuration; an absent field is untouched.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase", default)]
pub struct RemodelingFramesWindowConfigDiff {
    pub frame_cursor: Option<RemodelingFrameCursor>,
}

impl protocol::MutationDiff<RemodelingFramesWindowConfig> for RemodelingFramesWindowConfigDiff {}

impl protocol::ColdMutationDiff<RemodelingFramesWindowConfig> for RemodelingFramesWindowConfigDiff {
    fn absorb(&mut self, other: Self) {
        if other.frame_cursor.is_some() {
            self.frame_cursor = other.frame_cursor;
        }
    }

    fn apply(&self, unpublished: &mut RemodelingFramesWindowConfig, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let base = &*unpublished;
        let mut next = base.clone();
        if let Some(frame_cursor) = &self.frame_cursor {
            next.frame_cursor = frame_cursor.clone();
        }
        *unpublished = next;
        Ok(())
    }
}

impl protocol::DiffAlgebra<RemodelingFramesWindowConfig> for RemodelingFramesWindowConfigDiff {
    fn is_empty(&self) -> bool {
        self == &Self::default()
    }
}

impl protocol::ColdDiffAlgebra<RemodelingFramesWindowConfig> for RemodelingFramesWindowConfigDiff {
    fn inverse(&self, base: &RemodelingFramesWindowConfig) -> Self {
        Self {
            frame_cursor: self.frame_cursor.as_ref().map(|_| base.frame_cursor.clone()),
        }
    }
}
//#endregion 🔺️Diff
