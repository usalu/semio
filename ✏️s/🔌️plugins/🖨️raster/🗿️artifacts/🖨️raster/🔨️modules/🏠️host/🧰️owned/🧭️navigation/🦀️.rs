//! 🧭️ Shared Raster camera state and mutation codec.

#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

use semio_framework_value_derive::{FromValue, ToValue};

#[derive(semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::NativeReceive, Clone, Debug, PartialEq, ToValue, FromValue, semio_os_kernel::DslArtifact, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[dsl(layout = "lines")]
#[artifact(id = "s.raster.raster.composite-window.config", extension = "rastercompositewindowcfg")]
pub struct RasterCompositeWindowConfig {
    #[dsl(block)]
    pub viewport: store::Viewport2d,
    pub selection_merge: String,
    pub viewport_width: f64,
    pub viewport_height: f64,
    pub camera_initialized: bool,
}

impl Default for RasterCompositeWindowConfig {
    fn default() -> Self {
        Self { viewport: store::Viewport2d { x: 0.0, y: 0.0, zoom: 1.0 },selection_merge: "replace".into(), viewport_width: 0.0, viewport_height: 0.0, camera_initialized: false }
    }
}

impl store::ConfigRecord for RasterCompositeWindowConfig {}

/// 🩹️ Only fields owned by the initiating action are published or reverted.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner=semio_framework_pack_json)]
#[value(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct RasterCompositeWindowConfigSet {
    #[value(skip_serializing_if = "Option::is_none")]
    pub x: Option<f64>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub y: Option<f64>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub zoom: Option<f64>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub selection_merge: Option<String>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub viewport_width: Option<f64>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub viewport_height: Option<f64>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub camera_initialized: Option<bool>,
}

fn exchange_field<T>(field: &mut Option<T>, state: &mut T) {
    if let Some(next) = field.take() {
        *field = Some(std::mem::replace(state, next));
    }
}

impl RasterCompositeWindowConfigSet {
    pub fn camera_is_valid(&self) -> bool {
        store::Viewport2d {
            x: self.x.unwrap_or(0.0),
            y: self.y.unwrap_or(0.0),
            zoom: self.zoom.unwrap_or(1.0),
        }.validate().is_ok()
    }

    fn exchange(mut self, state: &mut RasterCompositeWindowConfig) -> Self {
        exchange_field(&mut self.x, &mut state.viewport.x);
        exchange_field(&mut self.y, &mut state.viewport.y);
        exchange_field(&mut self.zoom, &mut state.viewport.zoom);
        exchange_field(&mut self.selection_merge, &mut state.selection_merge);
        exchange_field(&mut self.viewport_width, &mut state.viewport_width);
        exchange_field(&mut self.viewport_height, &mut state.viewport_height);
        exchange_field(&mut self.camera_initialized, &mut state.camera_initialized);
        self
    }

    fn inverse_for(&self, base: &RasterCompositeWindowConfig) -> Self {
        Self {
            x: self.x.map(|_| base.viewport.x),
            y: self.y.map(|_| base.viewport.y),
            zoom: self.zoom.map(|_| base.viewport.zoom),
            selection_merge: self.selection_merge.as_ref().map(|_| base.selection_merge.clone()),
            viewport_width: self.viewport_width.map(|_| base.viewport_width),
            viewport_height: self.viewport_height.map(|_| base.viewport_height),
            camera_initialized: self.camera_initialized.map(|_| base.camera_initialized),
        }
    }
}

impl protocol::MutationDiff<RasterCompositeWindowConfig> for RasterCompositeWindowConfigSet {}

impl protocol::ColdMutationDiff<RasterCompositeWindowConfig> for RasterCompositeWindowConfigSet {
    fn absorb(&mut self, other: Self) {
        self.x = other.x.or(self.x);
        self.y = other.y.or(self.y);
        self.zoom = other.zoom.or(self.zoom);
        self.selection_merge = other.selection_merge.or(self.selection_merge.take());
        self.viewport_width = other.viewport_width.or(self.viewport_width);
        self.viewport_height = other.viewport_height.or(self.viewport_height);
        self.camera_initialized = other.camera_initialized.or(self.camera_initialized);
    }

    fn apply(&self, unpublished: &mut RasterCompositeWindowConfig, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        self.clone().exchange(unpublished);
        Ok(())
    }
}

impl protocol::DiffAlgebra<RasterCompositeWindowConfig> for RasterCompositeWindowConfigSet {
    fn is_empty(&self) -> bool {
        self.x.is_none()
            && self.y.is_none()
            && self.zoom.is_none()
            && self.selection_merge.is_none()
            && self.viewport_width.is_none()
            && self.viewport_height.is_none()
            && self.camera_initialized.is_none()
    }
}

impl protocol::ColdDiffAlgebra<RasterCompositeWindowConfig> for RasterCompositeWindowConfigSet {
    fn inverse(&self, base: &RasterCompositeWindowConfig) -> Self {
        self.inverse_for(base)
    }
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner=semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "kebab-case")]
pub enum RasterCompositeWindowConfigMutation {
    Set(RasterCompositeWindowConfigSet),
}

impl semio_plugin::WindowConfigApplyMutation<RasterCompositeWindowConfig> for RasterCompositeWindowConfigMutation {
    fn exchange(self, post: &mut RasterCompositeWindowConfig) -> Result<Self, (semio_framework_value::ValueError, Self)> {
        let Self::Set(patch) = self;
        Ok(Self::Set(patch.exchange(post)))
    }

    fn admissible(&self) -> bool {
        let Self::Set(patch) = self;
        !protocol::DiffAlgebra::is_empty(patch)
            && patch.camera_is_valid()
            && patch.viewport_width.is_none_or(|value| value.is_finite() && value >= 0.0)
            && patch.viewport_height.is_none_or(|value| value.is_finite() && value >= 0.0)
            && patch.selection_merge.as_deref().is_none_or(|value| matches!(value, "replace" | "add" | "subtract" | "intersect"))
    }
}

impl protocol::Mutation<RasterCompositeWindowConfig> for RasterCompositeWindowConfigMutation {
    type Diff = RasterCompositeWindowConfigSet;
    const DESCRIPTORS: &'static [protocol::MutationLeafDescriptor] = &[protocol::MutationLeafDescriptor {
        schema_version: 1,
        owner: "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️composite/🎚️config",
        semantic_kind: "set-window-config",
        display_name: "Set Raster Composite Window Configuration",
        emoji: "🎚️",
        aggregate_variant: "Set",
        payload_schema: "raster.composite-window.config",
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

impl protocol::ColdMutation<RasterCompositeWindowConfig> for RasterCompositeWindowConfigMutation {
    type ReferenceDiff = RasterCompositeWindowConfigSet;

    fn diff(&self, base: &RasterCompositeWindowConfig) -> protocol::MutationOutcome<Self::ReferenceDiff> {
        let Self::Set(patch) = self;
        protocol::MutationOutcome::new(RasterCompositeWindowConfigSet {
            x: patch.x.filter(|value| *value != base.viewport.x),
            y: patch.y.filter(|value| *value != base.viewport.y),
            zoom: patch.zoom.filter(|value| *value != base.viewport.zoom),
            selection_merge: patch.selection_merge.as_ref().filter(|value| *value != &base.selection_merge).cloned(),
            viewport_width: patch.viewport_width.filter(|value| *value != base.viewport_width),
            viewport_height: patch.viewport_height.filter(|value| *value != base.viewport_height),
            camera_initialized: patch.camera_initialized.filter(|value| *value != base.camera_initialized),
        })
    }

    fn inverse(&self, base: &RasterCompositeWindowConfig) -> Result<Vec<Self>, semio_framework_value::ValueError> {
        let Self::Set(patch) = self;
        Ok(vec![Self::Set(patch.inverse_for(base))])
    }
}

/// 📜️ Record-backed text form — the derived `__dsl_spec` grammar inside this window kind's semio
/// text envelope, the same shape every sibling window config prints.
impl pack::snapshot::ArtifactDsl for RasterCompositeWindowConfig {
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
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Dsl, 1).expect("valid Raster composite window envelope");
        store::semio_format::wrap_text(&envelope, &body)
    }
}

/// 🎒️ Record-backed pack form. `record_spec` is what the retained window-config loader reads to
/// decode a mounted pack field-by-field; returning `None` here would fail every retained load of
/// this window kind with `WindowConfigPackLoadDiagnostic::TypedState`.
impl pack::snapshot::ArtifactPack for RasterCompositeWindowConfig {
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
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for RasterCompositeWindowConfig {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}

impl store::os_store::codec_registry::native_snapshot::OriginalArtifactPackReceiving for RasterCompositeWindowConfig {
    type Receiving = store::os_store::codec_registry::native_snapshot::OriginalSnapshotRecordReceiving<Self>;

    fn original_pack_birth_demand() -> semio_framework_value::RetirementDemand {
        semio_framework_value::RetirementDemand { copy_bytes: size_of::<Self::Receiving>(), depth: 1, ..Default::default() }
    }

    fn admit_original_pack(source: &[u8], limits: protocol::PackLimits, native: &semio_framework_value::NativeDecodeControl<'_>, grant: semio_framework_value::RetainedCloneGrant) -> Result<Option<(Self::Receiving, semio_framework_value::RetainedCloneProgress)>, semio_framework_value::ValueError> {
        Self::Receiving::admit(source, <Self as pack::snapshot::ArtifactDsl>::envelope_id(), limits, native, grant)
    }
}

impl protocol::OpText for RasterCompositeWindowConfigMutation {
    fn print_op(&self) -> String { semio_framework_pack_json::to_json_string(self) }
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        semio_framework_pack_json::from_json_str(line, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| semio_framework_diagnostic::TextError::from_value_error(error, semio_framework_diagnostic::TextSpan::at(1, 1)))
    }
}

semio_os_kernel::original_pack_value_operation_receiving!(RasterCompositeWindowConfigMutation);

semio_os_kernel::field_set_mutations_binary!(RasterCompositeWindowConfigMutation);


/// 🪟️ Declares an owner for one Raster navigation window kind.
#[macro_export]
macro_rules! raster_navigation_owner {
    ($owner:ident, $kind:expr) => {
pub struct $owner;

impl semio_plugin::WindowConfigOwner for $owner {
    fn initial_state_demands()->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{Ok(semio_framework_value::RetirementDemand{copy_bytes:2*std::mem::size_of::<Self::State>()+7,capacity_bytes:7,depth:1,..Default::default()})}
    fn initial_state(grant:semio_framework_value::RetainedCloneGrant)->Result<(Self::State,semio_framework_value::RetainedCloneProgress),semio_framework_value::ValueError>{let d=Self::initial_state_demands()?;if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,d){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original window config birth is not funded"))}Ok((Self::State::default(),semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,retained_capacity_bytes:d.capacity_bytes,..Default::default()}))}
    fn initial_state_pack_source(state:&Self::State)->Result<(&dyn semio_framework_dsl_record::native_encoding::FieldProjectionSource,semio_framework_dsl_record::BorrowedRecordSpec),semio_framework_value::ValueError>{Ok((state,<Self::State as semio_framework_dsl_record::BorrowedDslRecord>::RECORD))}
    const WINDOW_KIND_ID: &'static str = $kind;
    const SCHEMA: &'static str = "raster.composite-window.config";
    const MAXIMUM_PUBLICATION_BYTES: usize = 4_096;
    type State = $crate::RasterCompositeWindowConfig;
    type Mutation = $crate::RasterCompositeWindowConfigMutation;

    fn native_pair_demands() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        Ok(semio_plugin::window_config_native_pair_demands::<Self::State>())
    }

    fn admit_native_pair(pack: &[u8], spr: &[u8], pack_limits: protocol::PackLimits, history_limits: store::os_store::codec_registry::native_snapshot::OriginalArtifactHistoryReadLimits, native: &mut semio_framework_value::NativeDecodeControl<'_>, grant: semio_framework_value::RetainedCloneGrant, output: &mut Option<Box<dyn semio_plugin::WindowConfigNativePairReceiving<Self::State>>>) -> Result<semio_framework_value::RetainedCloneProgress, store::os_store::codec_registry::native_snapshot::OriginalArtifactPairFailure> {
        semio_plugin::admit_window_config_native_pair::<Self::State>(pack, spr, pack_limits, history_limits, native, grant, output)
    }

    fn native_operation_wire() -> store::os_store::ArtifactOperationWire<Self::Mutation> {
        store::os_store::ArtifactOperationWire::canonical().with_original_pack_value_receiving()
    }

    type Edit = semio_plugin::WindowConfigApplyEdit<$crate::RasterCompositeWindowConfig, $crate::RasterCompositeWindowConfigMutation>;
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

    };
}
