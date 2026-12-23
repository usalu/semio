//! 🎚️ Persisted local navigation for one exact Drawing Canvas window.

use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::Fault;

#[derive(semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::NativeReceive, Clone, Debug, PartialEq, ToValue, FromValue, semio_os_kernel::DslArtifact, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[dsl(layout = "lines")]
#[artifact(id = "s.draw.drawing.viewer-canvas-window.config", extension = "drawingviewercanvaswindowcfg")]
pub struct DrawingViewerCanvasWindowConfig {
    #[dsl(block)]
    pub viewport: store::Viewport2d,
    pub framed: bool,
}

impl Default for DrawingViewerCanvasWindowConfig {
    fn default() -> Self {
        Self { viewport: store::Viewport2d { x: 0.0, y: 0.0, zoom: 1.0 },framed: false }
    }
}

/// 🔺️ Sparse delta of the persisted navigation: only the fields a mutation actually changes.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase", default)]
pub struct DrawingViewerCanvasWindowConfigDiff {
    #[value(skip_serializing_if = "Option::is_none")]
    pub viewport: Option<store::Viewport2d>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub framed: Option<bool>,
}

impl store::ConfigRecord for DrawingViewerCanvasWindowConfig {}

impl protocol::MutationDiff<DrawingViewerCanvasWindowConfig> for DrawingViewerCanvasWindowConfigDiff {}

impl protocol::ColdMutationDiff<DrawingViewerCanvasWindowConfig> for DrawingViewerCanvasWindowConfigDiff {
    fn absorb(&mut self, other: Self) {
        if other.viewport.is_some() {
            self.viewport = other.viewport;
        }
        if other.framed.is_some() {
            self.framed = other.framed;
        }
    }

    fn apply(&self, unpublished: &mut DrawingViewerCanvasWindowConfig, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let base = &*unpublished;
        *unpublished = DrawingViewerCanvasWindowConfig { viewport: self.viewport.clone().unwrap_or_else(|| base.viewport.clone()), framed: self.framed.unwrap_or(base.framed) };
        Ok(())
    }
}

impl protocol::DiffAlgebra<DrawingViewerCanvasWindowConfig> for DrawingViewerCanvasWindowConfigDiff {
    fn is_empty(&self) -> bool {
        self.viewport.is_none() && self.framed.is_none()
    }
}

impl protocol::ColdDiffAlgebra<DrawingViewerCanvasWindowConfig> for DrawingViewerCanvasWindowConfigDiff {
    fn inverse(&self, base: &DrawingViewerCanvasWindowConfig) -> Self {
        Self { viewport: self.viewport.as_ref().map(|_| base.viewport.clone()), framed: self.framed.map(|_| base.framed) }
    }
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner=semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "kebab-case")]
pub enum DrawingViewerCanvasWindowConfigMutation {
    Set(DrawingViewerCanvasWindowConfigSet),
}

/// 🎚️ Payload record of the one set mutation; its fields are the wire fields of the tagged `set` variant.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner=semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct DrawingViewerCanvasWindowConfigSet {
    pub viewport: store::Viewport2d,
    pub framed: bool,
}

impl semio_plugin::WindowConfigApplyMutation<DrawingViewerCanvasWindowConfig> for DrawingViewerCanvasWindowConfigMutation {
    fn exchange(self, post: &mut DrawingViewerCanvasWindowConfig) -> Result<Self, (semio_framework_value::ValueError, Self)> {
        Ok(match self {
            Self::Set(DrawingViewerCanvasWindowConfigSet { viewport, framed }) => Self::Set(DrawingViewerCanvasWindowConfigSet { viewport: std::mem::replace(&mut post.viewport, viewport), framed: std::mem::replace(&mut post.framed, framed) }),
        })
    }
    fn admissible(&self) -> bool {
        match self {
            Self::Set(DrawingViewerCanvasWindowConfigSet { viewport, .. }) => viewport.validate().is_ok(),
        }
    }
}

impl protocol::Mutation<DrawingViewerCanvasWindowConfig> for DrawingViewerCanvasWindowConfigMutation {
    type Diff = DrawingViewerCanvasWindowConfigDiff;
    const DESCRIPTORS: &'static [protocol::MutationLeafDescriptor] = &[protocol::MutationLeafDescriptor {
        schema_version: 1,
        owner: "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows/🖼️canvas/🎚️config",
        semantic_kind: "set-window-config",
        display_name: "Set Drawing Canvas Window Configuration",
        emoji: "🎚️",
        aggregate_variant: "Set",
        payload_schema: "drawing.viewer-canvas-window.config",
        text_opcode: None,
        binary_tag: None,
        invertibility: protocol::MutationInvertibility::ExplicitMutation,
        diff_participation: protocol::MutationDiffParticipation::Detect,
        outcome_classes: &[protocol::MutationOutcomeClass::Applied],
        composition: protocol::MutationComposition::Atomic,
        required_language_surfaces: &[
            protocol::MutationLanguageSurface::Rust,
            protocol::MutationLanguageSurface::Typescript,
            protocol::MutationLanguageSurface::JsonSchema,
            protocol::MutationLanguageSurface::Graphql,
            protocol::MutationLanguageSurface::Protobuf,
        ],
    }];

    fn descriptor(&self) -> &'static protocol::MutationLeafDescriptor { &Self::DESCRIPTORS[0] }
}

impl protocol::ColdMutation<DrawingViewerCanvasWindowConfig> for DrawingViewerCanvasWindowConfigMutation {
    type ReferenceDiff = DrawingViewerCanvasWindowConfigDiff;
    fn diff(&self, base: &DrawingViewerCanvasWindowConfig) -> protocol::MutationOutcome<Self::ReferenceDiff> {
        match self {
            Self::Set(DrawingViewerCanvasWindowConfigSet { viewport, framed }) => protocol::MutationOutcome::new(DrawingViewerCanvasWindowConfigDiff { viewport: (&base.viewport != viewport).then(|| viewport.clone()), framed: (base.framed != *framed).then_some(*framed) }),
        }
    }
    fn inverse(&self, base: &DrawingViewerCanvasWindowConfig) -> Result<Vec<Self>, semio_framework_value::ValueError> {
        Ok(vec![Self::Set(DrawingViewerCanvasWindowConfigSet { viewport: base.viewport.clone(), framed: base.framed })])
    }
}

/// 📜️ Record-backed text form — the derived `__dsl_spec` grammar inside this window kind's semio
/// text envelope, the same shape every sibling window config prints.
impl pack::snapshot::ArtifactDsl for DrawingViewerCanvasWindowConfig {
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
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Dsl, 1).expect("valid Drawing canvas window envelope");
        store::semio_format::wrap_text(&envelope, &body)
    }
}

/// 🎒️ Record-backed pack form. `record_spec` is what the retained window-config loader reads to
/// decode a mounted pack field-by-field; returning `None` here would fail every retained load of
/// this window kind with `WindowConfigPackLoadDiagnostic::TypedState`.
impl pack::snapshot::ArtifactPack for DrawingViewerCanvasWindowConfig {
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
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for DrawingViewerCanvasWindowConfig {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}

impl store::os_store::codec_registry::native_snapshot::OriginalArtifactPackReceiving for DrawingViewerCanvasWindowConfig {
    type Receiving = store::os_store::codec_registry::native_snapshot::OriginalSnapshotRecordReceiving<Self>;

    fn original_pack_birth_demand() -> semio_framework_value::RetirementDemand {
        semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Self::Receiving>(), depth: 1, ..Default::default() }
    }

    fn admit_original_pack(source: &[u8], limits: protocol::PackLimits, native: &semio_framework_value::NativeDecodeControl<'_>, grant: semio_framework_value::RetainedCloneGrant) -> Result<Option<(Self::Receiving, semio_framework_value::RetainedCloneProgress)>, semio_framework_value::ValueError> {
        Self::Receiving::admit(source, <Self as pack::snapshot::ArtifactDsl>::envelope_id(), limits, native, grant)
    }
}

impl protocol::OpText for DrawingViewerCanvasWindowConfigMutation {
    fn print_op(&self) -> String { semio_framework_pack_json::to_json_string(self) }
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        semio_framework_pack_json::from_json_str(line, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| semio_framework_diagnostic::TextError::from_value_error(error, semio_framework_diagnostic::TextSpan::at(1, 1)))
    }
}

semio_os_kernel::original_pack_value_operation_receiving!(DrawingViewerCanvasWindowConfigMutation);

semio_os_kernel::field_set_mutations_binary!(DrawingViewerCanvasWindowConfigMutation);

pub struct DrawingViewerCanvasWindowConfigOwner;

impl semio_plugin::WindowConfigOwner for DrawingViewerCanvasWindowConfigOwner {
    fn initial_state_demands()->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{Ok(semio_framework_value::RetirementDemand{copy_bytes:2*std::mem::size_of::<Self::State>(),depth:1,..Default::default()})}
    fn initial_state(grant:semio_framework_value::RetainedCloneGrant)->Result<(Self::State,semio_framework_value::RetainedCloneProgress),semio_framework_value::ValueError>{let d=Self::initial_state_demands()?;if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,d){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original window config birth is not funded"))}Ok((Self::State::default(),semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))}
    fn initial_state_pack_source(state:&Self::State)->Result<(&dyn semio_framework_dsl_record::native_encoding::FieldProjectionSource,semio_framework_dsl_record::BorrowedRecordSpec),semio_framework_value::ValueError>{Ok((state,<Self::State as semio_framework_dsl_record::BorrowedDslRecord>::RECORD))}
    const WINDOW_KIND_ID: &'static str = super::WINDOW_KIND_ID;
    const SCHEMA: &'static str = "drawing.viewer-canvas-window.config";
    const MAXIMUM_PUBLICATION_BYTES: usize = 4_096;
    type State = DrawingViewerCanvasWindowConfig;
    type Mutation = DrawingViewerCanvasWindowConfigMutation;

    fn native_pair_demands() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        Ok(semio_plugin::window_config_native_pair_demands::<Self::State>())
    }

    fn admit_native_pair(pack: &[u8], spr: &[u8], pack_limits: protocol::PackLimits, history_limits: store::os_store::codec_registry::native_snapshot::OriginalArtifactHistoryReadLimits, native: &mut semio_framework_value::NativeDecodeControl<'_>, grant: semio_framework_value::RetainedCloneGrant, output: &mut Option<Box<dyn semio_plugin::WindowConfigNativePairReceiving<Self::State>>>) -> Result<semio_framework_value::RetainedCloneProgress, store::os_store::codec_registry::native_snapshot::OriginalArtifactPairFailure> {
        semio_plugin::admit_window_config_native_pair::<Self::State>(pack, spr, pack_limits, history_limits, native, grant, output)
    }

    fn native_operation_wire() -> store::os_store::ArtifactOperationWire<Self::Mutation> {
        store::os_store::ArtifactOperationWire::canonical().with_original_pack_value_receiving()
    }

    type Edit = semio_plugin::WindowConfigApplyEdit<DrawingViewerCanvasWindowConfig, DrawingViewerCanvasWindowConfigMutation>;
    const MAXIMUM_PREPARATION_DEPTH: usize = 64;
    fn build_retained_edit() -> std::sync::Arc<Self::Edit> { std::sync::Arc::new(semio_plugin::WindowConfigApplyEdit::new()) }
    fn preparation_source_birth() -> semio_framework_value::retained_clone::RetainedCloneBirthDemand { semio_plugin::bounded_window_config_preparation_source_birth::<Self>() }
    fn build_store_owners(grant: semio_framework_value::RetainedCloneGrant) -> Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::State, Self::Mutation>, semio_framework_value::RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::State, Self::Mutation>> { semio_plugin::bounded_window_config_store_owners::<Self>(grant) }
    fn build_one_item_preparation_factory() -> std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::State, Self::Mutation>> { semio_plugin::bounded_window_config_preparation_factory::<Self>() }
    fn store_disposer_birth() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        semio_plugin::bounded_window_config_store_disposer_birth::<Self>()
    }
    fn build_store_disposer() -> Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ConfigStore<Self::State, Self::Mutation>>> { semio_plugin::bounded_window_config_store_disposer::<Self>() }
}

pub fn register(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), semio_plugin::Fault> {
    registry.register::<DrawingViewerCanvasWindowConfigOwner>()
}

pub fn current<C>(view: &semio_plugin::ConfigView<'_, C>) -> DrawingViewerCanvasWindowConfig {
    view.window::<DrawingViewerCanvasWindowConfigOwner>().cloned().unwrap_or_default()
}

pub fn from_snapshot(snapshot: Option<&semio_plugin::WindowConfigSnapshot>) -> DrawingViewerCanvasWindowConfig {
    snapshot
        .filter(|snapshot| snapshot.window_kind_id() == super::WINDOW_KIND_ID)
        .and_then(|snapshot| snapshot.get::<DrawingViewerCanvasWindowConfigOwner>())
        .cloned()
        .unwrap_or_default()
}

pub fn addressed(view: &semio_plugin::ViewModel, config: DrawingViewerCanvasWindowConfig) -> Result<semio_plugin::WindowConfigMutation, semio_plugin::Fault> {
    let id = view.window_id.as_deref().ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "drawing-canvas-window-required"))?;
    let kind = view.window_instances.iter().find(|window| window.id == id).map(|window| window.window_kind_id.as_str()).ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "drawing-canvas-window-stale"))?;
    if kind != super::WINDOW_KIND_ID {
        return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "drawing-canvas-window-kind-required"));
    }
    Ok(semio_plugin::WindowConfigMutation::of::<DrawingViewerCanvasWindowConfigOwner>(id, DrawingViewerCanvasWindowConfigMutation::Set(DrawingViewerCanvasWindowConfigSet { viewport: config.viewport, framed: config.framed })))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod window_ownership_tests;
