//! 🎚️ Persisted local state for one exact FEM 2D model window.

#[path = "🧬️schema/🦀️.rs"]
mod schema;
pub use schema::*;
pub use semio_s_artifact_fem_2d_editor_interaction::editor::fem2d::interaction::gumball::Fem2dGumballConfig;

impl Default for Fem2dModelWindowConfig {
    fn default() -> Self {
        Self { camera: semio_os_kernel::Viewport2d::default(), gumball: Fem2dGumballConfig::default() }
    }
}

impl pack::snapshot::ArtifactDsl for Fem2dModelWindowConfig {
    const EXTENSION: &'static str = "fem2dmodelwindowcfg";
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

impl pack::snapshot::ArtifactPack for Fem2dModelWindowConfig {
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
impl store::os_store::codec_registry::native_snapshot::OriginalArtifactPackReceiving for Fem2dModelWindowConfig {
    type Receiving = store::os_store::codec_registry::native_snapshot::OriginalSnapshotRecordReceiving<Self>;
    fn original_pack_birth_demand() -> semio_framework_value::RetirementDemand { semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Self::Receiving>(), depth: 1, ..Default::default() } }
    fn admit_original_pack(source: &[u8], limits: protocol::PackLimits, native: &semio_framework_value::NativeDecodeControl<'_>, grant: semio_framework_value::RetainedCloneGrant) -> Result<Option<(Self::Receiving, semio_framework_value::RetainedCloneProgress)>, semio_framework_value::ValueError> {
        Self::Receiving::admit(source, <Self as pack::snapshot::ArtifactDsl>::envelope_id(), limits, native, grant)
    }
}
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for Fem2dModelWindowConfig {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}

impl store::ConfigRecord for Fem2dModelWindowConfig {}

/// 📬️ The one field-set payload of the window-config mutation: the patch of exactly the fields it sets.
#[derive(Clone, Copy, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[dsl(keyword = "update")]
#[retained_clone(bitwise)]
pub struct Fem2dModelWindowConfigUpdate {
    #[dsl(block)]
    pub patch: Fem2dModelWindowConfigPatch,
}

#[derive(Clone, Copy, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[retained_clone(bitwise)]
pub enum Fem2dModelWindowConfigMutation {
    #[dsl(key = "update")]
    Update(Fem2dModelWindowConfigUpdate),
}

impl store::ArtifactOperationTargets for Fem2dModelWindowConfigMutation {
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

impl protocol::OpText for Fem2dModelWindowConfigMutation {
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        semio_framework_dsl_record::variants_text::parse_op(line)
    }
    fn print_op(&self) -> String {
        semio_framework_dsl_record::variants_text::print_op(self)
    }
}

impl protocol::OpBinary for Fem2dModelWindowConfigMutation {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        dsl::variants_binary::encode_op(self)
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        dsl::variants_binary::decode_op(bytes)
    }
}
semio_os_kernel::original_ordinal_operation_receiving!(Fem2dModelWindowConfigMutation);

impl protocol::Mutation<Fem2dModelWindowConfig> for Fem2dModelWindowConfigMutation  {

    type Diff = Fem2dModelWindowConfigPatch;
    const DESCRIPTORS: &'static [protocol::MutationLeafDescriptor] = &[protocol::MutationLeafDescriptor {
        schema_version: 1,
        owner: "✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧱️model/🎚️config",
        semantic_kind: "set-window-config",
        display_name: "Set FEM 2D Model Window Configuration",
        emoji: "🎚️",
        aggregate_variant: "Update",
        payload_schema: "fem.2d.modelwindowconfig",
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
impl protocol::ColdMutation<Fem2dModelWindowConfig> for Fem2dModelWindowConfigMutation  {
type ReferenceDiff = Fem2dModelWindowConfigPatch;
fn diff(&self, base: &Fem2dModelWindowConfig) -> protocol::MutationOutcome<Self::ReferenceDiff> {
        let Self::Update(Fem2dModelWindowConfigUpdate { patch }) = self;
        let changed = patch.against(base);
        if changed == Fem2dModelWindowConfigPatch::default() {
            protocol::MutationOutcome::new(changed).warning("mutation.no-op", "Window configuration is already current.")
        } else {
            protocol::MutationOutcome::new(changed)
        }
    }
fn inverse(&self, base: &Fem2dModelWindowConfig) -> Result<Vec<Self>, semio_framework_value::ValueError> {
        let Self::Update(Fem2dModelWindowConfigUpdate { patch }) = self;
        let changed = patch.against(base);
        Ok(if changed == Fem2dModelWindowConfigPatch::default() { Vec::new() } else { vec![Self::Update(Fem2dModelWindowConfigUpdate { patch: protocol::ColdDiffAlgebra::inverse(&changed, base) })] })
    }
}

impl semio_plugin::WindowConfigApplyMutation<Fem2dModelWindowConfig> for Fem2dModelWindowConfigMutation {
    fn exchange(self, post: &mut Fem2dModelWindowConfig) -> Result<Self, (semio_framework_value::ValueError, Self)> {
        let Self::Update(Fem2dModelWindowConfigUpdate { mut patch }) = self;
        if let Some(value) = patch.camera.as_mut() {
            std::mem::swap(value, &mut post.camera);
        }
        if let Some(value) = patch.gumball.as_mut() {
            std::mem::swap(value, &mut post.gumball);
        }
        Ok(Self::Update(Fem2dModelWindowConfigUpdate { patch }))
    }
    fn payload_bytes(&self) -> usize {
        let Self::Update(Fem2dModelWindowConfigUpdate { patch: _ }) = self;
        0
    }
}

pub struct Fem2dModelWindowConfigOwner;

impl semio_plugin::WindowConfigOwner for Fem2dModelWindowConfigOwner {
    fn initial_state_demands()->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{Ok(semio_framework_value::RetirementDemand{copy_bytes:2*std::mem::size_of::<Self::State>(),depth:1,..Default::default()})}
    fn initial_state(grant:semio_framework_value::RetainedCloneGrant)->Result<(Self::State,semio_framework_value::RetainedCloneProgress),semio_framework_value::ValueError>{let d=Self::initial_state_demands()?;if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,d){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original window config birth is not funded"))}Ok((Self::State::default(),semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))}
    fn initial_state_pack_source(state:&Self::State)->Result<(&dyn semio_framework_dsl_record::native_encoding::FieldProjectionSource,semio_framework_dsl_record::BorrowedRecordSpec),semio_framework_value::ValueError>{Ok((state,<Self::State as semio_framework_dsl_record::BorrowedDslRecord>::RECORD))}
    const WINDOW_KIND_ID: &'static str = super::WINDOW_KIND_ID;
    const SCHEMA: &'static str = "fem.2d.modelwindowconfig";
    const MAXIMUM_PUBLICATION_BYTES: usize = 16_384;
    type State = Fem2dModelWindowConfig;
    type Mutation = Fem2dModelWindowConfigMutation;
    type Edit = semio_plugin::WindowConfigApplyEdit<Fem2dModelWindowConfig, Fem2dModelWindowConfigMutation>;
    const MAXIMUM_PREPARATION_DEPTH: usize = 64;
    fn native_operation_wire() -> store::ArtifactOperationWire<Self::Mutation> {
        store::ArtifactOperationWire::canonical().with_original_binary_receiving().with_original_target(|operation| Some(operation))
    }
    fn native_pair_demands() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { Ok(semio_plugin::window_config_native_pair_demands::<Self::State>()) }
    fn admit_native_pair(pack: &[u8], spr: &[u8], pack_limits: protocol::PackLimits, history_limits: store::os_store::codec_registry::native_snapshot::OriginalArtifactHistoryReadLimits, native: &mut semio_framework_value::NativeDecodeControl<'_>, grant: semio_framework_value::RetainedCloneGrant, output: &mut Option<Box<dyn semio_plugin::WindowConfigNativePairReceiving<Self::State>>>) -> Result<semio_framework_value::RetainedCloneProgress, store::os_store::codec_registry::native_snapshot::OriginalArtifactPairFailure> { semio_plugin::admit_window_config_native_pair::<Self::State>(pack, spr, pack_limits, history_limits, native, grant, output) }
    fn build_retained_edit() -> std::sync::Arc<Self::Edit> {
        std::sync::Arc::new(semio_plugin::WindowConfigApplyEdit::new())
    }
    fn preparation_source_birth()->semio_framework_value::retained_clone::RetainedCloneBirthDemand{semio_plugin::bounded_window_config_preparation_source_birth::<Self>()}
    fn build_store_owners(grant:semio_framework_value::RetainedCloneGrant)->Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::State,Self::Mutation>,semio_framework_value::RetainedCloneProgress),store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::State,Self::Mutation>>{semio_plugin::bounded_window_config_store_owners::<Self>(grant)}
    fn build_one_item_preparation_factory() -> std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::State, Self::Mutation>> {
        semio_plugin::bounded_window_config_preparation_factory::<Self>()
    }
    fn store_disposer_birth() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        semio_plugin::bounded_window_config_store_disposer_birth::<Self>()
    }
    fn build_store_disposer() -> Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ConfigStore<Self::State, Self::Mutation>>> {
        semio_plugin::bounded_window_config_store_disposer::<Self>()
    }
}

pub fn current<C>(view: &semio_plugin::ConfigView<'_, C>) -> Fem2dModelWindowConfig {
    view.window::<Fem2dModelWindowConfigOwner>().cloned().unwrap_or_default()
}

/// 🪟️ The captured model-window partition, or `None` when the projection captured another window.
pub fn captured<C>(view: &semio_plugin::ConfigView<'_, C>) -> Option<Fem2dModelWindowConfig> {
    view.window::<Fem2dModelWindowConfigOwner>().cloned()
}

pub fn addressed(view: &semio_plugin::ViewModel, config: Fem2dModelWindowConfig) -> Result<semio_plugin::WindowConfigMutation, semio_plugin::Fault> {
    let id = view.window_id.as_deref().ok_or_else(|| semio_plugin::Fault::from("fem.window.required: command has no addressed window instance"))?;
    let kind = view.window_instances.iter().find(|window| window.id == id).map(|window| window.window_kind_id.as_str()).ok_or_else(|| semio_plugin::Fault::from("fem.window.stale: addressed window instance is not open"))?;
    if kind != <Fem2dModelWindowConfigOwner as semio_plugin::WindowConfigOwner>::WINDOW_KIND_ID {
        return Err(semio_plugin::Fault::from("fem.window.kind: addressed window has the wrong kind"));
    }
    Ok(addressed_to(id, config))
}

/// 🎚️ The whole-record publication into one exact model-window partition.
pub fn addressed_to(window_id: &str, config: Fem2dModelWindowConfig) -> semio_plugin::WindowConfigMutation {
    semio_plugin::WindowConfigMutation::of::<Fem2dModelWindowConfigOwner>(window_id, Fem2dModelWindowConfigMutation::Update(Fem2dModelWindowConfigUpdate { patch: Fem2dModelWindowConfigPatch::replacing(&config) }))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
