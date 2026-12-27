//! 🎚️ Persisted local preferences for one exact CAD world window instance.
use semio_s_artifact_cad_cad_model::snapshot::CadPaneId;
use semio_s_artifact_cad_cad_config::{CadConfig, cad_sun_config_to_world};
use semio_s_artifact_cad_cad_kit::{CadPlayRuntime, cad_runtime_from};
use crate as edit;
use semio_s_artifact_cad_cad_transient::CadWorldWindowTransient;
use semio_plugin::{ConfigView, Fault, ViewModel};
use std::collections::HashMap;

use semio_s_artifact_cad_cad_config::{CadDislocateOptions, CadSunConfig, CadWindowView};
use crate::{windows::building, windows::energy, windows::shape, windows::structure_classic};
use semio_s_artifact_cad_cad_model::snapshot::CadCamera;
use protocol::Mutation;
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(semio_framework_dsl_record_derive::DslRecord, Clone, Debug, PartialEq, ToValue, FromValue, semio_os_kernel::DslArtifact, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[artifact(extension = "cadworldwindowcfg")]
#[artifact(id = "cad.worldwindowconfig")]
#[dsl(layout = "lines")]
pub struct CadWorldWindowConfig {
    #[dsl(block)]
    pub camera: CadCamera,
    #[dsl(block)]
    pub sun: CadSunConfig,
    #[dsl(block)]
    pub dislocate_options: CadDislocateOptions,
    #[dsl(block)]
    pub view: CadWindowView,
    /// 🧭️ The construction plane this window draws on; empty is the ground plane.
    #[value(default, skip_serializing_if = "String::is_empty")]
    pub active_plane_id: String,
}

impl Default for CadWorldWindowConfig {
    fn default() -> Self {
        Self { camera: CadCamera::default(), sun: CadSunConfig::default(), dislocate_options: CadDislocateOptions::default(), view: CadWindowView::default(), active_plane_id: String::new() }
    }
}

impl pack::snapshot::ArtifactDsl for CadWorldWindowConfig {
    const EXTENSION: &'static str = Self::__DSL_EXTENSION;
    fn envelope_id() -> &'static str { Self::__DSL_ENVELOPE_ID }
    fn parse_dsl(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let body = store::semio_format::split_text_preamble(text).map_or(text, |(_, body)| body);
        let record = semio_framework_dsl_record::parse(body, &Self::__dsl_spec(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Document })?;
        Self::__dsl_from_record(&record)
    }
    fn print_dsl(&self) -> String {
        let body = semio_framework_dsl_record::print(&self.__dsl_to_record(), &Self::__dsl_spec(), semio_framework_dsl_record::JoinMode::Document);
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Dsl, 1).expect("valid CAD world-window envelope");
        store::semio_format::wrap_text(&envelope, &body)
    }
}

impl pack::snapshot::ArtifactPack for CadWorldWindowConfig {
    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        let body = store::pack_rt::encode_document(&Self::__dsl_spec(), &self.__dsl_to_record(), options)?;
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1).map_err(|error| store::PackError::from(error.into_value_error()))?;
        Ok(store::semio_format::wrap_binary(&envelope, &body))
    }
    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, body) = store::semio_format::unwrap_binary(bytes).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "CAD world-window pack envelope mismatch")));
        }
        let (record, _) = store::pack_rt::decode_document(&body, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, body) = store::semio_format::unwrap_binary_source(source).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "CAD world-window pack envelope mismatch")));
        }
        let (record, _) = store::pack_rt::decode_document_from_source(&body, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> { Some(Self::__dsl_spec()) }
}
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for CadWorldWindowConfig {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}

impl store::ConfigRecord for CadWorldWindowConfig {}

impl store::os_store::codec_registry::native_snapshot::OriginalArtifactPackReceiving for CadWorldWindowConfig {
    type Receiving = store::os_store::codec_registry::native_snapshot::OriginalSnapshotRecordReceiving<Self>;

    fn original_pack_birth_demand() -> semio_framework_value::RetirementDemand {
        semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Self::Receiving>(), depth: 1, ..Default::default() }
    }

    fn admit_original_pack(
        source: &[u8],
        limits: protocol::PackLimits,
        native: &semio_framework_value::NativeDecodeControl<'_>,
        grant: semio_framework_value::RetainedCloneGrant,
    ) -> Result<Option<(Self::Receiving, semio_framework_value::RetainedCloneProgress)>, semio_framework_value::ValueError> {
        Self::Receiving::admit(source, <Self as pack::snapshot::ArtifactDsl>::envelope_id(), limits, native, grant)
    }
}

/// 🔺️ Sparse delta of one world window's preferences: only the sub-records a mutation actually changes.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase", default)]
pub struct CadWorldWindowConfigDiff {
    #[value(skip_serializing_if = "Option::is_none")]
    pub camera: Option<CadCamera>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub sun: Option<CadSunConfig>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub dislocate_options: Option<CadDislocateOptions>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub active_plane_id: Option<String>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub view: Option<CadWindowView>,
}

impl protocol::MutationDiff<CadWorldWindowConfig> for CadWorldWindowConfigDiff {}

impl protocol::ColdMutationDiff<CadWorldWindowConfig> for CadWorldWindowConfigDiff {
    fn absorb(&mut self, other: Self) {
        if other.camera.is_some() {
            self.camera = other.camera;
        }
        if other.sun.is_some() {
            self.sun = other.sun;
        }
        if other.active_plane_id.is_some() {
            self.active_plane_id = other.active_plane_id;
        }
        if other.dislocate_options.is_some() {
            self.dislocate_options = other.dislocate_options;
        }
        if other.view.is_some() {
            self.view = other.view;
        }
    }

    fn apply(&self, unpublished: &mut CadWorldWindowConfig, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let base = &*unpublished;
        *unpublished = CadWorldWindowConfig { camera: self.camera.clone().unwrap_or_else(|| base.camera.clone()), sun: self.sun.clone().unwrap_or_else(|| base.sun.clone()), dislocate_options: self.dislocate_options.unwrap_or(base.dislocate_options), view: self.view.clone().unwrap_or_else(|| base.view.clone()), active_plane_id: self.active_plane_id.clone().unwrap_or_else(|| base.active_plane_id.clone()) };
        Ok(())
    }
}

impl protocol::DiffAlgebra<CadWorldWindowConfig> for CadWorldWindowConfigDiff {
    fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

impl protocol::ColdDiffAlgebra<CadWorldWindowConfig> for CadWorldWindowConfigDiff {
    fn inverse(&self, base: &CadWorldWindowConfig) -> Self {
        Self { camera: self.camera.as_ref().map(|_| base.camera.clone()), sun: self.sun.as_ref().map(|_| base.sun.clone()), dislocate_options: self.dislocate_options.map(|_| base.dislocate_options), view: self.view.as_ref().map(|_| base.view.clone()), active_plane_id: self.active_plane_id.as_ref().map(|_| base.active_plane_id.clone()) }
    }
}

/// 🎚️ The whole-record payload of [`CadWorldWindowConfigMutation::Set`]; its wire is `{"config": …}`.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[dsl(keyword = "set")]
pub struct CadWorldWindowConfigSet {
    #[dsl(block)]
    pub config: Box<CadWorldWindowConfig>,
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum CadWorldWindowConfigMutation {
    #[dsl(key = "set")]
    Set(CadWorldWindowConfigSet),
}
dsl::original_ordinal_operation_receiving!(CadWorldWindowConfigMutation);

impl store::snapshot_clone_preparation::ConfigApplyMutation<CadWorldWindowConfig> for CadWorldWindowConfigMutation {
    fn exchange(self, post: &mut CadWorldWindowConfig) -> Result<Self, (semio_framework_value::ValueError, Self)> {
        let Self::Set(CadWorldWindowConfigSet { mut config }) = self;
        std::mem::swap(config.as_mut(), post);
        Ok(Self::Set(CadWorldWindowConfigSet { config }))
    }
}

impl protocol::OpText for CadWorldWindowConfigMutation {
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        for (keyword, spec_fn) in &variants {
            if line == keyword || line.starts_with(&format!("{keyword} ")) {
                let record = semio_framework_dsl_record::parse(line, &(spec_fn.ordinary)(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Inline })?;
                return <Self as semio_framework_dsl_record::DslVariants>::from_named_record(keyword, &record);
            }
        }
        Err(semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue,(format!("unknown CAD world-window mutation '{line}'")).to_string(),semio_framework_diagnostic::TextSpan::at(1,1)))
    }
    fn print_op(&self) -> String {
        let (keyword, record) = <Self as semio_framework_dsl_record::DslVariants>::to_named_record(self);
        let spec = <Self as semio_framework_dsl_record::DslVariants>::variants().iter().find(|(key, _)| key == &keyword).map(|(_, spec)| (spec.ordinary)()).expect("world-window mutation variant");
        semio_framework_dsl_record::print(&record, &spec, semio_framework_dsl_record::JoinMode::Inline)
    }
}

impl protocol::OpBinary for CadWorldWindowConfigMutation {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> { dsl::variants_binary::encode_op(self) }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> { dsl::variants_binary::decode_op(bytes) }
}

impl Mutation<CadWorldWindowConfig> for CadWorldWindowConfigMutation {
    type Diff = CadWorldWindowConfigDiff;
    const DESCRIPTORS: &'static [protocol::MutationLeafDescriptor] = &[protocol::MutationLeafDescriptor {
        schema_version: 1,
        owner: "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🎚️config",
        semantic_kind: "set-window-config",
        display_name: "Set CAD World Window Configuration",
        emoji: "🎚️",
        aggregate_variant: "Set",
        payload_schema: "cad.worldwindowconfig",
        text_opcode: None,
        binary_tag: None,
        invertibility: protocol::MutationInvertibility::ExplicitMutation,
        diff_participation: protocol::MutationDiffParticipation::Detect,
        outcome_classes: &[protocol::MutationOutcomeClass::Applied, protocol::MutationOutcomeClass::NoOp],
        composition: protocol::MutationComposition::Atomic,
        required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],
    }];
    fn descriptor(&self) -> &'static protocol::MutationLeafDescriptor { &Self::DESCRIPTORS[0] }
}

impl protocol::ColdMutation<CadWorldWindowConfig> for CadWorldWindowConfigMutation {
    type ReferenceDiff = CadWorldWindowConfigDiff;
    fn diff(&self, base: &CadWorldWindowConfig) -> protocol::MutationOutcome<Self::ReferenceDiff> {
        let Self::Set(CadWorldWindowConfigSet { config }) = self;
        let diff = CadWorldWindowConfigDiff {
            camera: (base.camera != config.camera).then(|| config.camera.clone()),
            sun: (base.sun != config.sun).then(|| config.sun.clone()),
            dislocate_options: (base.dislocate_options != config.dislocate_options).then_some(config.dislocate_options),
            active_plane_id: (base.active_plane_id != config.active_plane_id).then(|| config.active_plane_id.clone()),
            view: (base.view != config.view).then(|| config.view.clone()),
        };
        if diff == CadWorldWindowConfigDiff::default() {
            return protocol::MutationOutcome::new(diff).warning("mutation.no-op", "CAD world-window configuration is already up to date.");
        }
        protocol::MutationOutcome::new(diff)
    }
    fn inverse(&self, base: &CadWorldWindowConfig) -> Result<Vec<Self>, semio_framework_value::ValueError> {
        Ok(vec![Self::Set(CadWorldWindowConfigSet { config: Box::new(base.clone()) })])
    }
}

macro_rules! cad_world_window_config_owner {
    ($owner:ident, $kind:path) => {
        pub struct $owner;
        impl semio_plugin::WindowConfigOwner for $owner {
    fn initial_state_demands()->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{Ok(semio_framework_value::RetirementDemand{copy_bytes:2*std::mem::size_of::<Self::State>(),depth:1,..Default::default()})}
    fn initial_state(grant:semio_framework_value::RetainedCloneGrant)->Result<(Self::State,semio_framework_value::RetainedCloneProgress),semio_framework_value::ValueError>{let d=Self::initial_state_demands()?;if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,d){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original window config birth is not funded"))}Ok((Self::State::default(),semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))}
    fn initial_state_pack_source(state:&Self::State)->Result<(&dyn semio_framework_dsl_record::native_encoding::FieldProjectionSource,semio_framework_dsl_record::BorrowedRecordSpec),semio_framework_value::ValueError>{Ok((state,<Self::State as semio_framework_dsl_record::BorrowedDslRecord>::RECORD))}
            const WINDOW_KIND_ID: &'static str = $kind;
            const SCHEMA: &'static str = "cad.worldwindowconfig";
            const MAXIMUM_PUBLICATION_BYTES: usize = 65_536;
            type State = crate::windows::config::CadWorldWindowConfig;
            type Mutation = crate::windows::config::CadWorldWindowConfigMutation;
            type Edit = store::snapshot_clone_preparation::ConfigApplyEdit<crate::windows::config::CadWorldWindowConfig, crate::windows::config::CadWorldWindowConfigMutation>;
            const MAXIMUM_PREPARATION_DEPTH: usize = 64;

            fn native_pair_demands() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
                Ok(semio_plugin::window_config_native_pair_demands::<Self::State>())
            }

            fn admit_native_pair(
                pack: &[u8],
                spr: &[u8],
                pack_limits: protocol::PackLimits,
                history_limits: store::os_store::codec_registry::native_snapshot::OriginalArtifactHistoryReadLimits,
                native: &mut semio_framework_value::NativeDecodeControl<'_>,
                grant: semio_framework_value::RetainedCloneGrant,
                output: &mut Option<Box<dyn semio_plugin::WindowConfigNativePairReceiving<Self::State>>>,
            ) -> Result<semio_framework_value::RetainedCloneProgress, store::os_store::codec_registry::native_snapshot::OriginalArtifactPairFailure> {
                semio_plugin::admit_window_config_native_pair::<Self::State>(pack, spr, pack_limits, history_limits, native, grant, output)
            }

            fn native_operation_wire() -> store::os_store::ArtifactOperationWire<Self::Mutation> {
                store::os_store::ArtifactOperationWire::canonical().with_original_ordinal_binary_receiving()
            }

            fn build_retained_edit() -> std::sync::Arc<Self::Edit> {
                std::sync::Arc::new(store::snapshot_clone_preparation::ConfigApplyEdit::new())
            }
            fn preparation_source_birth() -> semio_framework_value::retained_clone::RetainedCloneBirthDemand { semio_plugin::bounded_window_config_preparation_source_birth::<Self>() }
    fn build_store_owners(grant: semio_framework_value::RetainedCloneGrant) -> Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::State, Self::Mutation>, semio_framework_value::RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::State, Self::Mutation>> { semio_plugin::bounded_window_config_store_owners::<Self>(grant) }
            fn build_one_item_preparation_factory() -> std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::State, Self::Mutation>> { semio_plugin::bounded_window_config_preparation_factory::<Self>() }
            fn store_disposer_birth() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { semio_plugin::bounded_window_config_store_disposer_birth::<Self>() }
    fn build_store_disposer() -> Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ConfigStore<Self::State, Self::Mutation>>> { semio_plugin::bounded_window_config_store_disposer::<Self>() }
        }
    };
}
pub(crate) use cad_world_window_config_owner;

pub fn current<C>(view: &semio_plugin::ConfigView<'_, C>) -> CadWorldWindowConfig {
    let Some(snapshot) = view.window else { return CadWorldWindowConfig::default() };
    match snapshot.window_kind_id() {
        shape::WINDOW_KIND_ID => snapshot.get::<shape::config::CadShapeWindowConfigOwner>(),
        building::WINDOW_KIND_ID => snapshot.get::<building::config::CadBuildingWindowConfigOwner>(),
        energy::WINDOW_KIND_ID => snapshot.get::<energy::config::CadEnergyWindowConfigOwner>(),
        structure_classic::WINDOW_KIND_ID => snapshot.get::<structure_classic::config::CadStructureClassicWindowConfigOwner>(),
        _ => None,
    }
    .cloned()
    .unwrap_or_default()
}

pub fn addressed(view: &semio_plugin::ViewModel, config: CadWorldWindowConfig) -> Result<semio_plugin::WindowConfigMutation, semio_plugin::Fault> {
    let id = view.window_id.as_deref().ok_or_else(|| semio_plugin::Fault::from("cad.window.required: command has no addressed window instance"))?;
    let kind = view.window_instances.iter().find(|window| window.id == id).map(|window| window.window_kind_id.as_str()).ok_or_else(|| semio_plugin::Fault::from("cad.window.stale: addressed window instance is not open"))?;
    let mutation = CadWorldWindowConfigMutation::Set(CadWorldWindowConfigSet { config: Box::new(config) });
    match kind {
        shape::WINDOW_KIND_ID => Ok(semio_plugin::WindowConfigMutation::of::<shape::config::CadShapeWindowConfigOwner>(id, mutation)),
        building::WINDOW_KIND_ID => Ok(semio_plugin::WindowConfigMutation::of::<building::config::CadBuildingWindowConfigOwner>(id, mutation)),
        energy::WINDOW_KIND_ID => Ok(semio_plugin::WindowConfigMutation::of::<energy::config::CadEnergyWindowConfigOwner>(id, mutation)),
        structure_classic::WINDOW_KIND_ID => Ok(semio_plugin::WindowConfigMutation::of::<structure_classic::config::CadStructureClassicWindowConfigOwner>(id, mutation)),
        _ => Err(semio_plugin::Fault::from("cad.window.kind: addressed window is not a CAD world window")),
    }
}

pub fn addressed_from_context(ctx: &semio_s_artifact_cad_cad_kit::CadDispatchCtx, config: CadWorldWindowConfig) -> Result<semio_plugin::WindowConfigMutation, semio_plugin::Fault> {
    addressed(ctx.view_state.as_ref().ok_or_else(|| semio_plugin::Fault::from("cad.window.required: command has no view state"))?, config)
}

/// 🎯️ Applies a pane-addressed config mutation only to the authenticated invoking window.
pub fn addressed_for_pane(ctx: &semio_s_artifact_cad_cad_kit::CadDispatchCtx, pane: Option<&str>, config: CadWorldWindowConfig) -> Result<semio_plugin::WindowConfigMutation, semio_plugin::Fault> {
    let view = ctx.view_state.as_ref().ok_or_else(|| semio_plugin::Fault::from("cad.window.required: command has no view state"))?;
    if let Some(pane) = pane {
        cad_pane_for_address(view, pane)?;
    }
    addressed(view, config)
}

/// 🧭️ Resolves a CAD pane alias. Qualified instance addresses require the host's window inventory.
pub fn cad_pane_alias(address: &str) -> Option<CadPaneId> {
    if address.starts_with("window:") {
        return None;
    }
    let suffix = address.rsplit('/').next().unwrap_or(address);
    CadPaneId::all().into_iter().find(|candidate| semio_s_artifact_cad_cad_kit::cad_pane_suffix(*candidate) == suffix)
}

/// 🪪️ Resolves a pane address against the invoking host window, requiring exact equality for concrete instances.
pub fn cad_pane_for_address(view: &ViewModel, address: &str) -> Result<CadPaneId, Fault> {
    let instance = address.strip_prefix("window:").unwrap_or(address);
    if view.window_instances.iter().any(|window| window.id == instance) {
        if view.window_id.as_deref() != Some(instance) {
            return Err(Fault::from(format!("cad.window.pane-mismatch: command addresses a different open window '{instance}'")));
        }
        return cad_pane_of_window(view, instance);
    }

    let named = cad_pane_alias(address).ok_or_else(|| Fault::from(format!("cad.window.pane-unknown: '{address}' names no CAD pane")))?;
    let invoking = cad_pane_from_view(view)?;
    if named != invoking {
        return Err(Fault::from(format!("cad.window.pane-mismatch: command addresses pane '{address}' but was invoked from the {} window", semio_s_artifact_cad_cad_kit::cad_pane_suffix(invoking))));
    }
    Ok(named)
}

/// 🪟️ Resolves CAD command routing from the host window or, for a standalone command, a declared pane alias.
pub fn cad_pane_for_command(ctx: &semio_s_artifact_cad_cad_kit::CadDispatchCtx, address: Option<&str>) -> Result<CadPaneId, Fault> {
    match (ctx.view_state.as_ref().filter(|view| view.window_id.is_some()), address) {
        (Some(view), Some(address)) => cad_pane_for_address(view, address),
        (Some(view), None) => cad_pane_from_view(view),
        (None, Some(address)) => cad_pane_alias(address).ok_or_else(|| Fault::from(format!("cad.window.pane-unknown: '{address}' names no standalone CAD pane"))),
        (None, None) => Ok(CadPaneId::Shape),
    }
}

//#region 🪢️TaxonomyMounts
#[path = "🧬️schema/🦀️.rs"]
pub mod schema;
//#endregion 🪢️TaxonomyMounts

//#region 🔖️Runtime
/// 🪟️ Maps a pane to the window-KIND id whose Dislocate options it owns — the typed-command
/// counterpart of the pre-B1 `view_state.window_id` resolution.
pub fn cad_window_id_for_pane(pane: CadPaneId) -> &'static str {
    match pane {
        CadPaneId::Shape => shape::WINDOW_KIND_ID,
        CadPaneId::Building => building::WINDOW_KIND_ID,
        CadPaneId::Energy => energy::WINDOW_KIND_ID,
        CadPaneId::StructureClassic => structure_classic::WINDOW_KIND_ID,
    }
}
/// 🎯️ Resolves the addressed CAD pane from the host's concrete window instance.
pub fn cad_pane_from_view(view: &ViewModel) -> Result<CadPaneId, Fault> {
    let window_id = view.window_id.as_deref().ok_or_else(|| Fault::from("cad.window.invalid: command has no addressed window instance"))?;
    cad_pane_of_window(view, window_id)
}
/// 🎯️ Resolves the CAD pane of one open window instance by its kind.
pub fn cad_pane_of_window(view: &ViewModel, window_id: &str) -> Result<CadPaneId, Fault> {
    let window_kind_id = view
        .window_instances
        .iter()
        .find(|window| window.id == window_id)
        .map(|window| window.window_kind_id.as_str())
        .ok_or_else(|| Fault::from("cad.window.invalid: addressed window instance is not open"))?;
    match window_kind_id {
        shape::WINDOW_KIND_ID => Ok(CadPaneId::Shape),
        building::WINDOW_KIND_ID => Ok(CadPaneId::Building),
        energy::WINDOW_KIND_ID => Ok(CadPaneId::Energy),
        structure_classic::WINDOW_KIND_ID => Ok(CadPaneId::StructureClassic),
        _ => Err(Fault::from("cad.window.invalid: addressed window kind is not a CAD pane")),
    }
}
/// 🔀️ The `CadConfig` + window transient -> `CadPlayRuntime` boundary every command handler and render opens with.
pub fn runtime_of(cfg: &ConfigView<'_, CadConfig>, transient: &CadWorldWindowTransient) -> CadPlayRuntime {
    let mut runtime = cad_runtime_from(cfg.snapshot, transient);
    let window = edit::windows::config::current(cfg);
    runtime.sun = cad_sun_config_to_world(&window.sun);
    runtime.camera = window.camera.clone();
    runtime.camera_building = window.camera.clone();
    runtime.camera_energy = window.camera.clone();
    runtime.camera_structure_classic = window.camera;
    if let Some(session) = runtime.engagement_session.as_mut() {
        session.scene.1 = semio_s_artifact_cad_cad_interaction::SnapOff::from_names(window.view.snaps_off.iter().map(String::as_str)).with_grid_step(window.view.grid_step);
    }
    runtime.view = window.view;
    runtime.active_plane_id = window.active_plane_id.clone();
    runtime.dislocate_options_by_window_id = HashMap::from([
        (shape::WINDOW_KIND_ID.to_string(), window.dislocate_options),
        (building::WINDOW_KIND_ID.to_string(), window.dislocate_options),
        (energy::WINDOW_KIND_ID.to_string(), window.dislocate_options),
        (structure_classic::WINDOW_KIND_ID.to_string(), window.dislocate_options),
    ]);
    runtime
}
//#endregion 🔖️Runtime
