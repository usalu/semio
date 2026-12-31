//! 🎚️ Persisted local view configuration of one exact Remodeling viewer Model window: the layers it draws, the
//! display mode, the selected recovered camera and whether it looks through it. The viewer's only writes.

use semio_framework_value::{NativeDecodeControl, RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::inspection::InspectionChoice;
use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::RemodelingDisplay;
use store::os_store::codec_registry::native_snapshot::{OriginalArtifactPackReceiving, OriginalSnapshotRecordReceiving};

/// 👁️ Everything a viewer window chooses to show; `selected_camera` is empty for none.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_dsl_record_derive::DslReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct RemodelingViewerShow {
    #[value(default)]
    pub representation: String,
    pub mesh: bool,
    pub dense: bool,
    pub sparse: bool,
    pub cameras: bool,
    pub gcps: bool,
    pub display: String,
    pub selected_camera: String,
    pub viewing: bool,
    pub point_colours: String,
    pub frame_picture: String,
    pub depth_view: u32,
    pub match_pair: u32,
    pub match_number: u32,
    pub photos: bool,
    pub selected_occurrence: String,
}

impl Default for RemodelingViewerShow {
    fn default() -> Self { Self { representation: String::new(), mesh: true, dense: true, sparse: true, cameras: true, gcps: true, display: RemodelingDisplay::default().word().into(), selected_camera: String::new(), selected_occurrence: String::new(), viewing: false, point_colours: "photo".into(), frame_picture: "photo".into(), depth_view: 0, match_pair: 0, match_number: 0, photos: true } }
}

impl RemodelingViewerShow {
    /// 🎨️ The display mode these settings name.
    pub fn display(&self) -> RemodelingDisplay { RemodelingDisplay::from_word(&self.display).unwrap_or_default() }

    /// 🗳️ The inspection choice as the shared views read it.
    pub fn inspection(&self) -> InspectionChoice {
        InspectionChoice { point_colours: self.point_colours.clone(), picture: self.frame_picture.clone(), view: self.depth_view, pair: self.match_pair, match_number: self.match_number }
    }

    /// ✍️ Keeps an inspection choice.
    pub fn set_inspection(&mut self, choice: InspectionChoice) {
        (self.point_colours, self.frame_picture, self.depth_view, self.match_pair, self.match_number) = (choice.point_colours, choice.picture, choice.view, choice.pair, choice.match_number);
    }

    /// 👁️ Whether the layer `layer` is drawn; `None` for an unknown layer.
    pub fn layer(&mut self, layer: &str) -> Option<&mut bool> {
        match layer {
            "mesh" => Some(&mut self.mesh),
            "dense" => Some(&mut self.dense),
            "sparse" => Some(&mut self.sparse),
            "cameras" => Some(&mut self.cameras),
            "photos" => Some(&mut self.photos),
            "gcps" => Some(&mut self.gcps),
            _ => None,
        }
    }
}

#[derive(semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_os_kernel::DslArtifact, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase")]
#[dsl(layout = "lines")]
#[artifact(id = "s.remodel.remodeling.viewerwindowconfig", extension = "remodelingviewerwindowcfg")]
pub struct RemodelingViewerWindowConfig {
    #[dsl(block)]
    pub show: RemodelingViewerShow,
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "kebab-case")]
pub enum RemodelingViewerWindowConfigMutation {
    SetShow { show: RemodelingViewerShow },
}

impl protocol::Mutation<RemodelingViewerWindowConfig> for RemodelingViewerWindowConfigMutation {
    type Diff = RemodelingViewerWindowConfigDiff;
    const DESCRIPTORS: &'static [protocol::MutationLeafDescriptor] = &[protocol::MutationLeafDescriptor {
        schema_version: 1,
        owner: "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows/🧊️model/🎚️config",
        semantic_kind: "set-show",
        display_name: "Set Remodeling Viewer Window Shown Content",
        emoji: "🎚️",
        aggregate_variant: "SetShow",
        payload_schema: "remodeling.viewerwindowconfig",
        text_opcode: None,
        binary_tag: None,
        invertibility: protocol::MutationInvertibility::ExplicitMutation,
        diff_participation: protocol::MutationDiffParticipation::Detect,
        outcome_classes: &[protocol::MutationOutcomeClass::Applied],
        composition: protocol::MutationComposition::Atomic,
        required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],
    }];
    fn descriptor(&self) -> &'static protocol::MutationLeafDescriptor {
        &Self::DESCRIPTORS[0]
    }
}

impl protocol::ColdMutation<RemodelingViewerWindowConfig> for RemodelingViewerWindowConfigMutation {
    type ReferenceDiff = RemodelingViewerWindowConfigDiff;
    fn diff(&self, base: &RemodelingViewerWindowConfig) -> protocol::MutationOutcome<Self::ReferenceDiff> {
        let Self::SetShow { show } = self;
        match &base.show == show {
            true => protocol::MutationOutcome::empty().warning("mutation.no-op", "Window configuration is unchanged."),
            false => protocol::MutationOutcome::new(RemodelingViewerWindowConfigDiff { show: Some(show.clone()) }),
        }
    }
    fn inverse(&self, base: &RemodelingViewerWindowConfig) -> Result<Vec<Self>, semio_framework_value::ValueError> {
        Ok(vec![Self::SetShow { show: base.show.clone() }])
    }
}

/// 📜️ Record-backed text form — the derived `__dsl_spec` grammar inside this window kind's semio
/// text envelope, the same shape every sibling window config prints.
impl pack::snapshot::ArtifactDsl for RemodelingViewerWindowConfig {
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
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Dsl, 1).expect("valid Remodeling viewer window envelope");
        store::semio_format::wrap_text(&envelope, &body)
    }
}

/// 🎒️ Record-backed pack form. `record_spec` is what the retained window-config loader reads to
/// decode a mounted pack field-by-field; returning `None` here would fail every retained load of
/// this window kind with `WindowConfigPackLoadDiagnostic::TypedState`.
impl pack::snapshot::ArtifactPack for RemodelingViewerWindowConfig {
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
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for RemodelingViewerWindowConfig {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}

impl OriginalArtifactPackReceiving for RemodelingViewerWindowConfig {
    type Receiving = OriginalSnapshotRecordReceiving<Self>;

    fn original_pack_birth_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: std::mem::size_of::<Self::Receiving>(), depth: 1, ..Default::default() }
    }

    fn admit_original_pack(
        source: &[u8],
        limits: protocol::PackLimits,
        native: &NativeDecodeControl<'_>,
        grant: RetainedCloneGrant,
    ) -> Result<Option<(Self::Receiving, RetainedCloneProgress)>, ValueError> {
        Self::Receiving::admit(source, <Self as pack::snapshot::ArtifactDsl>::envelope_id(), limits, native, grant)
    }
}

impl store::ConfigRecord for RemodelingViewerWindowConfig {}
impl protocol::OpText for RemodelingViewerWindowConfigMutation {
    fn print_op(&self) -> String { semio_framework_pack_json::to_json_string(self) }
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> { semio_framework_pack_json::from_json_str(line, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| semio_framework_diagnostic::TextError::from_value_error(error, semio_framework_diagnostic::TextSpan::at(1, 1))) }
}
impl protocol::OpBinary for RemodelingViewerWindowConfigMutation {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> { Ok(protocol::os_pack::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(self))) }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        let value = protocol::os_pack::pack_rt::decode_wire_value(bytes).map_err(|error| protocol::ProtocolError::Malformed { what: "window config operation", offset: 0, detail: error.to_string() })?; semio_framework_value::FromValue::from_value(value).map_err(|error: semio_framework_value::ValueError| protocol::ProtocolError::Malformed { what: "window config operation", offset: 0, detail: error.to_string() })
    }
}
semio_os_kernel::original_pack_value_operation_receiving!(RemodelingViewerWindowConfigMutation, raw);

impl RemodelingViewerWindowConfigMutation {
    fn target_segment(&self, index: usize) -> Result<&'static [u8], ValueError> {
        if index != 0 {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "Window target segment is absent"));
        }
        Ok(b"show")
    }
}

impl store::os_store::ArtifactOperationTargets for RemodelingViewerWindowConfigMutation {
    fn len(&self) -> usize { 1 }

    fn segment_len(&self, index: usize) -> Result<usize, ValueError> {
        Ok(self.target_segment(index)?.len())
    }

    fn read_segment(&self, index: usize, offset: usize, output: &mut [u8]) -> Result<usize, ValueError> {
        let source = self.target_segment(index)?.get(offset..).ok_or_else(|| {
            ValueError::literal(ValueRefusalKind::InvalidValue, "Window target offset is outside its source")
        })?;
        let count = source.len().min(output.len());
        output[..count].copy_from_slice(&source[..count]);
        Ok(count)
    }
}

impl semio_plugin::app::WindowConfigApplyMutation<RemodelingViewerWindowConfig> for RemodelingViewerWindowConfigMutation {
    fn exchange(self, post: &mut RemodelingViewerWindowConfig) -> Result<Self, (semio_framework_value::ValueError, Self)> {
        let Self::SetShow { show } = self;
        Ok(Self::SetShow { show: std::mem::replace(&mut post.show, show) })
    }
}

pub struct RemodelingViewerWindowConfigOwner;

impl semio_plugin::WindowConfigOwner for RemodelingViewerWindowConfigOwner {
    fn initial_state_demands()->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{Ok(semio_framework_value::RetirementDemand{copy_bytes:2*std::mem::size_of::<Self::State>(),depth:1,..Default::default()})}
    fn initial_state(grant:semio_framework_value::RetainedCloneGrant)->Result<(Self::State,semio_framework_value::RetainedCloneProgress),semio_framework_value::ValueError>{let d=Self::initial_state_demands()?;if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,d){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original window config birth is not funded"))}Ok((Self::State::default(),semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))}
    fn initial_state_pack_source(state:&Self::State)->Result<(&dyn semio_framework_dsl_record::native_encoding::FieldProjectionSource,semio_framework_dsl_record::BorrowedRecordSpec),semio_framework_value::ValueError>{Ok((state,<Self::State as semio_framework_dsl_record::BorrowedDslRecord>::RECORD))}
    const WINDOW_KIND_ID: &'static str = super::WINDOW_KIND_ID;
    const SCHEMA: &'static str = "remodeling.viewerwindowconfig";
    const MAXIMUM_PUBLICATION_BYTES: usize = 65_536;
    type State = RemodelingViewerWindowConfig;
    type Mutation = RemodelingViewerWindowConfigMutation;
    type Edit = semio_plugin::app::WindowConfigApplyEdit<RemodelingViewerWindowConfig, RemodelingViewerWindowConfigMutation>;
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

pub fn current<C>(view: &semio_plugin::ConfigView<'_, C>) -> RemodelingViewerWindowConfig { view.window::<RemodelingViewerWindowConfigOwner>().cloned().unwrap_or_default() }
pub fn from_snapshot(snapshot: Option<&semio_plugin::WindowConfigSnapshot>) -> RemodelingViewerWindowConfig { snapshot.and_then(|snapshot| snapshot.get::<RemodelingViewerWindowConfigOwner>()).cloned().unwrap_or_default() }
/// 🪟️ The write of `show` into the dispatching viewer Model window.
pub fn addressed(view: &semio_plugin::ViewModel, show: RemodelingViewerShow) -> Result<semio_plugin::WindowConfigMutation, semio_plugin::Fault> {
    let id = view.window_id.as_deref().filter(|id| view.window_instances.iter().any(|window| window.id == *id && window.window_kind_id == super::WINDOW_KIND_ID)).ok_or_else(|| semio_plugin::Fault::from("remodeling-model-window-required"))?;
    Ok(semio_plugin::WindowConfigMutation::of::<RemodelingViewerWindowConfigOwner>(id, RemodelingViewerWindowConfigMutation::SetShow { show }))
}

//#region 🔺️Diff
/// 🔺️ Sparse field delta for the window configuration; an absent field is untouched.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase", default)]
pub struct RemodelingViewerWindowConfigDiff {
    pub show: Option<RemodelingViewerShow>,
}

impl protocol::MutationDiff<RemodelingViewerWindowConfig> for RemodelingViewerWindowConfigDiff {}

impl protocol::ColdMutationDiff<RemodelingViewerWindowConfig> for RemodelingViewerWindowConfigDiff {
    fn absorb(&mut self, other: Self) {
        if other.show.is_some() {
            self.show = other.show;
        }
    }

    fn apply(&self, unpublished: &mut RemodelingViewerWindowConfig, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        if let Some(show) = &self.show {
            unpublished.show = show.clone();
        }
        Ok(())
    }
}

impl protocol::DiffAlgebra<RemodelingViewerWindowConfig> for RemodelingViewerWindowConfigDiff {
    fn is_empty(&self) -> bool {
        self == &Self::default()
    }
}

impl protocol::ColdDiffAlgebra<RemodelingViewerWindowConfig> for RemodelingViewerWindowConfigDiff {
    fn inverse(&self, base: &RemodelingViewerWindowConfig) -> Self {
        Self { show: self.show.as_ref().map(|_| base.show.clone()) }
    }
}
//#endregion 🔺️Diff
