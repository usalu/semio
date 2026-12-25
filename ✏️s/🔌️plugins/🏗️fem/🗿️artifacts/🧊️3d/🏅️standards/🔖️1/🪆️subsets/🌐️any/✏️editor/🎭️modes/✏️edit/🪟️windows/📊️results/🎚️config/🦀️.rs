//! 🎚️ Persisted local state for one exact FEM 3D results window.

#[path = "🧬️schema/🦀️.rs"]
mod schema;
pub use schema::*;

impl Default for Fem3dResultsWindowConfig {
    fn default() -> Self {
        Self { camera: semio_s_artifact_fem_3d_scene::viewport::INITIAL, result_source_id: None, result_mode: semio_s_fem_app_surface::ResultMode::Static, result_mode_index: 0, contour_scalar: semio_s_fem_app_surface::ContourScalar::VonMises, animation: semio_s_fem_app_surface::FemPlaybackSettings::default() }
    }
}

impl pack::snapshot::ArtifactDsl for Fem3dResultsWindowConfig {
    const EXTENSION: &'static str = "fem3dresultswindowcfg";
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
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Dsl, 1).expect("valid FEM window-config envelope");
        store::semio_format::wrap_text(&envelope, &body)
    }
}

impl pack::snapshot::ArtifactPack for Fem3dResultsWindowConfig {
    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        let body = store::pack_rt::encode_document(&Self::__dsl_spec(), &self.__dsl_to_record(), options)?;
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1).map_err(|error| store::PackError::from(error.into_value_error()))?;
        Ok(store::semio_format::wrap_binary(&envelope, &body))
    }
    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, body) = store::semio_format::unwrap_binary(bytes).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "FEM window-config pack envelope mismatch")));
        }
        let (record, _) = store::pack_rt::decode_document(&body, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, body) = store::semio_format::unwrap_binary_source(source).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "FEM window-config pack envelope mismatch")));
        }
        let (record, _) = store::pack_rt::decode_document_from_source(&body, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> {
        Some(Self::__dsl_spec())
    }
}
impl semio_os_store_codec_registry::native_snapshot::OriginalArtifactPackReceiving for Fem3dResultsWindowConfig {
    type Receiving = semio_os_store_codec_registry::native_snapshot::OriginalSnapshotRecordReceiving<Self>;
    fn original_pack_birth_demand() -> semio_framework_value::RetirementDemand { semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Self::Receiving>(), depth: 1, ..Default::default() } }
    fn admit_original_pack(source: &[u8], limits: protocol::PackLimits, native: &semio_framework_value::NativeDecodeControl<'_>, grant: semio_framework_value::RetainedCloneGrant) -> Result<Option<(Self::Receiving, semio_framework_value::RetainedCloneProgress)>, semio_framework_value::ValueError> {
        Self::Receiving::admit(source, <Self as pack::snapshot::ArtifactDsl>::envelope_id(), limits, native, grant)
    }
}

impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for Fem3dResultsWindowConfig {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}

impl store::ConfigRecord for Fem3dResultsWindowConfig {}

/// 📬️ The one field-set payload of the window-config mutation: the patch of exactly the fields it sets.
#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[dsl(keyword = "update")]
pub struct Fem3dResultsWindowConfigUpdate {
    #[dsl(block)]
    pub patch: Box<Fem3dResultsWindowConfigPatch>,
}

#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum Fem3dResultsWindowConfigMutation {
    #[dsl(key = "update")]
    Update(Fem3dResultsWindowConfigUpdate),
}


impl semio_os_store_operation_wire::ArtifactOperationTargets for Fem3dResultsWindowConfigMutation {
    fn len(&self) -> usize { 1 }
    fn segment_len(&self, index: usize) -> Result<usize, semio_framework_value::ValueError> {
        if index == 0 { Ok(6) } else { Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "Window target ordinal is absent")) }
    }
    fn read_segment(&self, index: usize, offset: usize, output: &mut [u8]) -> Result<usize, semio_framework_value::ValueError> {
        if index != 0 || offset > 6 { return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "Window target ordinal is absent")); }
        let source = &b"update"[offset..];
        let count = source.len().min(output.len());
        output[..count].copy_from_slice(&source[..count]);
        Ok(count)
    }
}

impl protocol::OpText for Fem3dResultsWindowConfigMutation {
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        semio_framework_dsl_record::variants_text::parse_op(line)
    }
    fn print_op(&self) -> String {
        semio_framework_dsl_record::variants_text::print_op(self)
    }
}

impl protocol::OpBinary for Fem3dResultsWindowConfigMutation {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        dsl::variants_binary::encode_op(self)
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        dsl::variants_binary::decode_op(bytes)
    }
}
semio_os_kernel::original_ordinal_operation_receiving!(Fem3dResultsWindowConfigMutation);

impl protocol::Mutation<Fem3dResultsWindowConfig> for Fem3dResultsWindowConfigMutation  {

    type Diff = Fem3dResultsWindowConfigPatch;
    const DESCRIPTORS: &'static [protocol::MutationLeafDescriptor] = &[protocol::MutationLeafDescriptor {
        schema_version: 1,
        owner: "✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🎚️config",
        semantic_kind: "set-window-config",
        display_name: "Set FEM 3D Results Window Configuration",
        emoji: "🎚️",
        aggregate_variant: "Update",
        payload_schema: "fem.3d.resultswindowconfig",
        text_opcode: None,
        binary_tag: None,
        invertibility: protocol::MutationInvertibility::ExplicitMutation,
        diff_participation: protocol::MutationDiffParticipation::Detect,
        outcome_classes: &[protocol::MutationOutcomeClass::Applied, protocol::MutationOutcomeClass::NoOp],
        composition: protocol::MutationComposition::Atomic,
        required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],
    }];
    fn descriptor(&self) -> &'static protocol::MutationLeafDescriptor {
        &Self::DESCRIPTORS[0]
    }



}
impl protocol::ColdMutation<Fem3dResultsWindowConfig> for Fem3dResultsWindowConfigMutation  {
type ReferenceDiff = Fem3dResultsWindowConfigPatch;
fn diff(&self, base: &Fem3dResultsWindowConfig) -> protocol::MutationOutcome<Self::ReferenceDiff> {
        let Self::Update(Fem3dResultsWindowConfigUpdate { patch }) = self;
        let changed = patch.against(base);
        if changed == Fem3dResultsWindowConfigPatch::default() {
            protocol::MutationOutcome::new(changed).warning("mutation.no-op", "Window configuration is already current.")
        } else {
            protocol::MutationOutcome::new(changed)
        }
    }
fn inverse(&self, base: &Fem3dResultsWindowConfig) -> Result<Vec<Self>, semio_framework_value::ValueError> {
        let Self::Update(Fem3dResultsWindowConfigUpdate { patch }) = self;
        let changed = patch.against(base);
        Ok(if changed == Fem3dResultsWindowConfigPatch::default() { Vec::new() } else { vec![Self::Update(Fem3dResultsWindowConfigUpdate { patch: Box::new(protocol::ColdDiffAlgebra::inverse(&changed, base)) })] })
    }
}

impl semio_plugin::WindowConfigApplyMutation<Fem3dResultsWindowConfig> for Fem3dResultsWindowConfigMutation {
    fn exchange(self, post: &mut Fem3dResultsWindowConfig) -> Result<Self, (semio_framework_value::ValueError, Self)> {
        let Self::Update(Fem3dResultsWindowConfigUpdate { mut patch }) = self;
        if let Some(change) = patch.camera.as_mut() {
            std::mem::swap(change, &mut post.camera);
        }
        if let Some(change) = patch.result_source_id.as_mut() {
            std::mem::swap(&mut change.id, &mut post.result_source_id);
        }
        if let Some(value) = patch.result_mode.as_mut() {
            std::mem::swap(value, &mut post.result_mode);
        }
        if let Some(value) = patch.result_mode_index.as_mut() {
            std::mem::swap(value, &mut post.result_mode_index);
        }
        if let Some(value) = patch.contour_scalar.as_mut() {
            std::mem::swap(value, &mut post.contour_scalar);
        }
        if let Some(value) = patch.animation.as_mut() {
            value.exchange(&mut post.animation);
        }
        Ok(Self::Update(Fem3dResultsWindowConfigUpdate { patch }))
    }
    fn payload_bytes(&self) -> usize {
        let Self::Update(Fem3dResultsWindowConfigUpdate { patch }) = self;
        patch.result_source_id.as_ref().and_then(|change| change.id.as_ref()).map_or(0, String::len)
    }
}

pub struct Fem3dResultsWindowConfigOwner;

impl semio_plugin::WindowConfigOwner for Fem3dResultsWindowConfigOwner {
    fn initial_state_demands()->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{Ok(semio_framework_value::RetirementDemand{copy_bytes:2*std::mem::size_of::<Self::State>(),depth:1,..Default::default()})}
    fn initial_state(grant:semio_framework_value::RetainedCloneGrant)->Result<(Self::State,semio_framework_value::RetainedCloneProgress),semio_framework_value::ValueError>{let d=Self::initial_state_demands()?;if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,d){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original window config birth is not funded"))}Ok((Self::State::default(),semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))}
    fn initial_state_pack_source(state:&Self::State)->Result<(&dyn semio_framework_dsl_record::native_encoding::FieldProjectionSource,semio_framework_dsl_record::BorrowedRecordSpec),semio_framework_value::ValueError>{Ok((state,<Self::State as semio_framework_dsl_record::BorrowedDslRecord>::RECORD))}
    const WINDOW_KIND_ID: &'static str = super::FEM3D_WINDOW_RESULTS;
    const SCHEMA: &'static str = "fem.3d.resultswindowconfig";
    const MAXIMUM_PUBLICATION_BYTES: usize = 16_384;
    type State = Fem3dResultsWindowConfig;
    type Mutation = Fem3dResultsWindowConfigMutation;
    type Edit = semio_plugin::WindowConfigApplyEdit<Fem3dResultsWindowConfig, Fem3dResultsWindowConfigMutation>;
    const MAXIMUM_PREPARATION_DEPTH: usize = 64;
    fn native_operation_wire() -> semio_os_store_operation_wire::ArtifactOperationWire<Self::Mutation> {
        semio_os_store_operation_wire::original_edit::with_original_edit_message(semio_os_store_operation_wire::ArtifactOperationWire::canonical().with_original_binary_receiving().with_original_target(|operation| Some(operation)))
    }
    fn native_pair_demands() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { Ok(semio_plugin::window_config_native_pair_demands::<Self::State>()) }
    fn admit_native_pair(pack: &[u8], spr: &[u8], pack_limits: protocol::PackLimits, history_limits: semio_os_store_codec_registry::native_snapshot::OriginalArtifactHistoryReadLimits, native: &mut semio_framework_value::NativeDecodeControl<'_>, grant: semio_framework_value::RetainedCloneGrant, output: &mut Option<Box<dyn semio_plugin::WindowConfigNativePairReceiving<Self::State>>>) -> Result<semio_framework_value::RetainedCloneProgress, semio_os_store_codec_registry::native_snapshot::OriginalArtifactPairFailure> { semio_plugin::admit_window_config_native_pair::<Self::State>(pack, spr, pack_limits, history_limits, native, grant, output) }
    fn build_retained_edit() -> std::sync::Arc<Self::Edit> {
        std::sync::Arc::new(semio_plugin::WindowConfigApplyEdit::new())
    }
    fn preparation_source_birth()->semio_framework_value::retained_clone::RetainedCloneBirthDemand{semio_plugin::bounded_window_config_preparation_source_birth::<Self>()}
    fn build_store_owners(grant:semio_framework_value::RetainedCloneGrant)->Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::State,Self::Mutation>,semio_framework_value::RetainedCloneProgress),store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::State,Self::Mutation>>{semio_plugin::bounded_window_config_store_owners::<Self>(grant)}
    fn build_one_item_preparation_factory() -> std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::State, Self::Mutation>> {
        semio_plugin::bounded_window_config_preparation_factory::<Self>()
    }
    fn store_disposer_birth() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { semio_plugin::bounded_window_config_store_disposer_birth::<Self>() }
    fn build_store_disposer() -> Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ConfigStore<Self::State, Self::Mutation>>> {
        semio_plugin::bounded_window_config_store_disposer::<Self>()
    }
}

pub fn current<C>(view: &semio_plugin::ConfigView<'_, C>) -> Fem3dResultsWindowConfig {
    view.window::<Fem3dResultsWindowConfigOwner>().cloned().unwrap_or_default()
}

/// 🎞️ The playback the results window DRAWS: the persisted settings composed with the window's clock, resting while it has none.
pub fn effective(config: &Fem3dResultsWindowConfig, clock: Option<&semio_s_artifact_fem_2d_results_state::transient::FemPlaybackClock>) -> semio_s_fem_app_surface::FemResultsAnimation {
    clock.copied().unwrap_or(semio_s_artifact_fem_2d_results_state::transient::FemPlaybackClock::REST).drawn_with(config.animation)
}

/// 🪟️ The captured results-window partition, or `None` when the projection captured another window
/// (a panel projection binds to the FOCUSED pane) — the read side that lets a panel tell "live state"
/// from "the defaults of a pane it cannot see".
pub fn captured<C>(view: &semio_plugin::ConfigView<'_, C>) -> Option<Fem3dResultsWindowConfig> {
    view.window::<Fem3dResultsWindowConfigOwner>().cloned()
}

thread_local! {
    static SHADOW: std::cell::RefCell<std::collections::HashMap<String, Fem3dResultsWindowConfig>> = std::cell::RefCell::new(std::collections::HashMap::new());
}

/// 🪞️ Remembers the last state of one results window, so the app-level panel — which a host binds only to the FOCUSED pane — can still read the state of a results window the user last left.
pub fn remember(window_id: &str, config: &Fem3dResultsWindowConfig) {
    SHADOW.with(|shadow| { shadow.borrow_mut().insert(window_id.to_owned(), config.clone()); });
}

/// 🪞️ The state [`remember`] last stored for one results window.
pub fn remembered(window_id: &str) -> Option<Fem3dResultsWindowConfig> {
    SHADOW.with(|shadow| shadow.borrow().get(window_id).cloned())
}

/// 🩹️ The sparse publication of only the display fields a gesture named (all of them for `None`; a mode change also carries the source it may have cleared), so a write made while another pane holds focus never resets the fields it did not touch.
pub fn addressed_fields(window_id: &str, config: &Fem3dResultsWindowConfig, field: Option<&str>) -> semio_plugin::WindowConfigMutation {
    let named = |name: &str| field.is_none_or(|field| field == name || (name == "sourceId" && field == "mode"));
    let patch = Fem3dResultsWindowConfigPatch {
        result_source_id: named("sourceId").then(|| FemResultSourceChange { id: config.result_source_id.clone() }),
        result_mode: named("mode").then(|| config.result_mode.clone()),
        result_mode_index: named("modeIndex").then_some(config.result_mode_index),
        contour_scalar: named("contourScalar").then_some(config.contour_scalar),
        ..Default::default()
    };
    semio_plugin::WindowConfigMutation::of::<Fem3dResultsWindowConfigOwner>(window_id, Fem3dResultsWindowConfigMutation::Update(Fem3dResultsWindowConfigUpdate { patch: Box::new(patch) }))
}

/// 🪟️ The results-window instance a command both READS through [`current`] and writes back.
///
/// `requested` is the `windowId` a panel control tagged onto its own arguments (the puzzle3d
/// Settings-panel rule): a panel projection carries no `window_id` of its own, so without the tag a
/// split layout would retune whichever pane happened to be focused. An explicit tag therefore wins —
/// but only over the ROSTER, never over the captured partition: `WindowConfigOwnerRegistry::capture`
/// binds `ConfigView::window` to `window_id`, or for a panel to `focused_window_id`, and that
/// snapshot is the state [`current`] hands the caller. Writing a DIFFERENT window than the one just
/// read would publish one pane's state into another's, so that pair is refused by name instead.
pub fn addressed_window_id<C>(cfg: &semio_plugin::ConfigView<'_, C>, view: &semio_plugin::ViewModel, requested: Option<&str>) -> Result<String, semio_plugin::Fault> {
    let kind_id = <Fem3dResultsWindowConfigOwner as semio_plugin::WindowConfigOwner>::WINDOW_KIND_ID;
    let requested = requested.filter(|id| !id.is_empty());
    let captured = cfg.window.filter(|snapshot| snapshot.window_kind_id() == kind_id).map(|snapshot| snapshot.window_id().to_string());
    if let Some(requested) = requested {
        if view.window_instances.iter().any(|window| window.id == requested && window.window_kind_id == kind_id) {
            return match captured {
                Some(captured) if captured != requested => Err(semio_plugin::Fault::from(format!("fem.window.mismatch: control asked for results window '{requested}' but the captured configuration is '{captured}'"))),
                _ => Ok(requested.to_string()),
            };
        }
        return Err(semio_plugin::Fault::from(format!("fem.window.stale: '{requested}' is not an open FEM 3D results window")));
    }
    if let Some(captured) = captured {
        return Ok(captured);
    }
    let id = view.window_id.as_deref().ok_or_else(|| semio_plugin::Fault::from("fem.window.required: command has no addressed window instance"))?;
    let kind = view.window_instances.iter().find(|window| window.id == id).map(|window| window.window_kind_id.as_str()).ok_or_else(|| semio_plugin::Fault::from("fem.window.stale: addressed window instance is not open"))?;
    if kind != kind_id {
        return Err(semio_plugin::Fault::from("fem.window.kind: the result display belongs to a results window; run it from the Results window"));
    }
    Ok(id.to_string())
}

/// 🎚️ The whole-record publication into one exact results-window partition.
pub fn addressed_to(window_id: &str, config: Fem3dResultsWindowConfig) -> semio_plugin::WindowConfigMutation {
    semio_plugin::WindowConfigMutation::of::<Fem3dResultsWindowConfigOwner>(window_id, Fem3dResultsWindowConfigMutation::Update(Fem3dResultsWindowConfigUpdate { patch: Box::new(Fem3dResultsWindowConfigPatch::replacing(&config)) }))
}

/// 🎬️ The sparse publication of ONLY the named playback settings, so a gesture made while another pane holds focus never resets the camera, source or mode it did not touch.
pub fn addressed_playback(window_id: &str, patch: semio_s_fem_app_surface::FemPlaybackPatch) -> semio_plugin::WindowConfigMutation {
    semio_plugin::WindowConfigMutation::of::<Fem3dResultsWindowConfigOwner>(window_id, Fem3dResultsWindowConfigMutation::Update(Fem3dResultsWindowConfigUpdate { patch: Box::new(Fem3dResultsWindowConfigPatch { animation: Some(patch), ..Default::default() }) }))
}

pub fn addressed(view: &semio_plugin::ViewModel, config: Fem3dResultsWindowConfig) -> Result<semio_plugin::WindowConfigMutation, semio_plugin::Fault> {
    let id = view.window_id.as_deref().ok_or_else(|| semio_plugin::Fault::from("fem.window.required: command has no addressed window instance"))?;
    let kind = view.window_instances.iter().find(|window| window.id == id).map(|window| window.window_kind_id.as_str()).ok_or_else(|| semio_plugin::Fault::from("fem.window.stale: addressed window instance is not open"))?;
    if kind != <Fem3dResultsWindowConfigOwner as semio_plugin::WindowConfigOwner>::WINDOW_KIND_ID {
        return Err(semio_plugin::Fault::from("fem.window.kind: addressed window has the wrong kind"));
    }
    Ok(addressed_to(id, config))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

#[cfg(test)]
#[test]
fn bounded_store_disposer_birth_matches_layout() {
    type Owner = Fem3dResultsWindowConfigOwner;
    let law: serde_json::Value = serde_json::from_str(include_str!("disposer-birth.json")).expect("neutral disposer birth law");
    let demand = <Owner as semio_plugin::WindowConfigOwner>::store_disposer_birth().expect("explicit bounded disposer birth");
    let disposer = <Owner as semio_plugin::WindowConfigOwner>::build_store_disposer();
    assert_eq!(demand.capacity_bytes, std::alloc::Layout::for_value(disposer.as_ref()).size());
    assert_eq!(demand.depth, law["depth"].as_u64().unwrap() as usize);
    assert_eq!(demand.copy_bytes, law["copyBytes"].as_u64().unwrap() as usize);
    assert_eq!(demand.release_bytes, law["releaseBytes"].as_u64().unwrap() as usize);
}
