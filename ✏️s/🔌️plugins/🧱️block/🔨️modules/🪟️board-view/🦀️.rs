//! 🪟️ The kept view of one Block board window: where the person last panned or zoomed its canvas. It is persisted local window
//! configuration, one per window instance, never part of the shared document and never on an undo history. Mounted by each
//! Block editor with a board window, which names that window `BLOCK_BOARD_VIEW_WINDOW_KIND`.

use semio_plugin::{Canvas2dScene, ConfigView, Fault, ViewModel, WindowConfigMutation, WindowConfigOwnerRegistry};

#[path = "🧬️schema/🦀️.rs"]
mod schema;
pub use schema::{BlockBoardView, BlockBoardWindowConfig};

/// 🎥️ The action a canvas publishes its view with.
pub const BLOCK_BOARD_VIEW_ACTION: &str = "setCamera";

impl pack::snapshot::ArtifactDsl for BlockBoardWindowConfig {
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
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Dsl, 1).expect("valid Block board view envelope");
        store::semio_format::wrap_text(&envelope, &body)
    }
}

impl pack::snapshot::ArtifactPack for BlockBoardWindowConfig {
    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        let inner = store::pack_rt::encode_document(&Self::__dsl_spec(), &self.__dsl_to_record(), options)?;
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1).map_err(|error| store::PackError::from(error.into_value_error()))?;
        Ok(store::semio_format::wrap_binary(&envelope, &inner))
    }
    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, inner) = store::semio_format::unwrap_binary(bytes).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "Block board view pack envelope mismatch")));
        }
        let (record, _) = store::pack_rt::decode_document(&inner, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, inner) = store::semio_format::unwrap_binary_source(source).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "Block board view pack envelope mismatch")));
        }
        let (record, _) = store::pack_rt::decode_document_from_source(&inner, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> {
        Some(Self::__dsl_spec())
    }
}

impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for BlockBoardWindowConfig {
    fn reference_snapshot_codec() -> Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>> {
        Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())
    }
}

impl store::os_store::codec_registry::native_snapshot::OriginalArtifactPackReceiving for BlockBoardWindowConfig {
    type Receiving = store::os_store::codec_registry::native_snapshot::OriginalSnapshotRecordReceiving<Self>;

    fn original_pack_birth_demand() -> semio_framework_value::RetirementDemand {
        semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Self::Receiving>(), depth: 1, ..Default::default() }
    }

    fn admit_original_pack(source: &[u8], limits: protocol::PackLimits, native: &semio_framework_value::NativeDecodeControl<'_>, grant: semio_framework_value::RetainedCloneGrant) -> Result<Option<(Self::Receiving, semio_framework_value::RetainedCloneProgress)>, semio_framework_value::ValueError> {
        Self::Receiving::admit(source, <Self as pack::snapshot::ArtifactDsl>::envelope_id(), limits, native, grant)
    }
}

semio_os_kernel::config_record! {
    record: BlockBoardWindowConfig,
    diff: BlockBoardWindowConfigDiff,
    set: BlockBoardWindowConfigMutation,
    owner: "✏️s/🔌️plugins/🧱️block/🔨️modules/🪟️board-view",
    payload_schema: "block.boardwindowconfig",
    emoji: "🎥️",
    fields: {
        view: BlockBoardView => SetView "set-view",
    },
}

semio_os_kernel::field_set_mutations_text!(BlockBoardWindowConfigMutation { SetView "set-view" });
semio_os_kernel::field_set_mutations_binary!(BlockBoardWindowConfigMutation);
semio_os_kernel::original_pack_value_operation_receiving!(BlockBoardWindowConfigMutation);

/// 🗝️ Owns the board window's kept view.
pub struct BlockBoardWindowConfigOwner;

impl semio_plugin::WindowConfigOwner for BlockBoardWindowConfigOwner {
    fn initial_state_demands() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        Ok(semio_framework_value::RetirementDemand { copy_bytes: 2 * std::mem::size_of::<Self::State>(), depth: 1, ..Default::default() })
    }
    fn initial_state(grant: semio_framework_value::RetainedCloneGrant) -> Result<(Self::State, semio_framework_value::RetainedCloneProgress), semio_framework_value::ValueError> {
        let demand = Self::initial_state_demands()?;
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) {
            return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit, "original window config birth is not funded"));
        }
        Ok((Self::State::default(), semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
    fn initial_state_pack_source(state: &Self::State) -> Result<(&dyn semio_framework_dsl_record::native_encoding::FieldProjectionSource, semio_framework_dsl_record::BorrowedRecordSpec), semio_framework_value::ValueError> {
        Ok((state, <Self::State as semio_framework_dsl_record::BorrowedDslRecord>::RECORD))
    }
    const WINDOW_KIND_ID: &'static str = crate::BLOCK_BOARD_VIEW_WINDOW_KIND;
    const SCHEMA: &'static str = "block.boardwindowconfig";
    const MAXIMUM_PUBLICATION_BYTES: usize = 4_096;
    type State = BlockBoardWindowConfig;
    type Mutation = BlockBoardWindowConfigMutation;
    type Edit = semio_plugin::app::WindowConfigApplyEdit<BlockBoardWindowConfig, BlockBoardWindowConfigMutation>;
    const MAXIMUM_PREPARATION_DEPTH: usize = 64;

    fn native_pair_demands() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        Ok(semio_plugin::window_config_native_pair_demands::<Self::State>())
    }

    fn admit_native_pair(pack: &[u8], spr: &[u8], pack_limits: protocol::PackLimits, history_limits: store::os_store::codec_registry::native_snapshot::OriginalArtifactHistoryReadLimits, native: &mut semio_framework_value::NativeDecodeControl<'_>, grant: semio_framework_value::RetainedCloneGrant, output: &mut Option<Box<dyn semio_plugin::WindowConfigNativePairReceiving<Self::State>>>) -> Result<semio_framework_value::RetainedCloneProgress, store::os_store::codec_registry::native_snapshot::OriginalArtifactPairFailure> {
        semio_plugin::admit_window_config_native_pair::<Self::State>(pack, spr, pack_limits, history_limits, native, grant, output)
    }

    fn native_operation_wire() -> store::os_store::ArtifactOperationWire<Self::Mutation> {
        store::os_store::ArtifactOperationWire::canonical().with_original_pack_value_receiving()
    }

    fn build_retained_edit() -> std::sync::Arc<Self::Edit> {
        std::sync::Arc::new(semio_plugin::app::WindowConfigApplyEdit::new())
    }

    fn preparation_source_birth() -> semio_framework_value::retained_clone::RetainedCloneBirthDemand {
        semio_plugin::bounded_window_config_preparation_source_birth::<Self>()
    }

    fn build_store_owners(grant: semio_framework_value::RetainedCloneGrant) -> Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::State, Self::Mutation>, semio_framework_value::RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::State, Self::Mutation>> {
        semio_plugin::bounded_window_config_store_owners::<Self>(grant)
    }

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

/// 📇️ Registers the owner with the editor's window-config registry.
pub fn register(registry: &mut WindowConfigOwnerRegistry) -> Result<(), Fault> {
    registry.register::<BlockBoardWindowConfigOwner>()
}

/// 👁️ The kept view of the addressed window, none (zoom 0) for a window that never kept one.
pub fn current<C>(view: &ConfigView<'_, C>) -> BlockBoardView {
    view.window::<BlockBoardWindowConfigOwner>().map(|config| config.view).unwrap_or_default()
}

fn board_window(view: Option<&ViewModel>) -> Option<&str> {
    let view = view?;
    let id = view.window_id.as_deref()?;
    view.window_instances.iter().any(|window| window.id == id && window.window_kind_id == crate::BLOCK_BOARD_VIEW_WINDOW_KIND).then_some(id)
}

/// 🎯️ The config owner a command verb publishes into: the board window that sent its view.
pub fn window_target<'a>(verb: &str, view: Option<&'a ViewModel>) -> Result<Option<(&'a str, &'static str)>, Fault> {
    Ok((verb == BLOCK_BOARD_VIEW_ACTION).then(|| board_window(view)).flatten().map(|id| (id, crate::BLOCK_BOARD_VIEW_WINDOW_KIND)))
}

/// 💾️ The window-config writes that keep `published` for the drawing with framing revision `revision`; none without a board window or a
/// usable camera, and the store drops a write that changes nothing.
pub fn keep(view: Option<&ViewModel>, published: BlockBoardView, revision: u32) -> Vec<WindowConfigMutation> {
    board_window(view).filter(|_| published.usable()).map(|id| WindowConfigMutation::of::<BlockBoardWindowConfigOwner>(id, BlockBoardWindowConfigMutation::SetView(BlockBoardView { revision, ..published }))).into_iter().collect()
}

/// 🖼️ Shows `kept` on a framed scene and asks the canvas to report the views the person sets. A view kept for this drawing is the
/// scene camera; unless it was a fit, it also ends the framing, so the canvas opens where the person left it.
pub fn show(kept: &BlockBoardView, scene: &mut Canvas2dScene) {
    let Some(revision) = scene.framing.as_ref().map(|framing| framing.revision) else { return };
    if let Some(head) = scene.layers_json.strip_suffix(']') {
        let separator = if head.ends_with('[') { "" } else { "," };
        scene.layers_json = format!("{head}{separator}{{\"id\":\"block-kept-view\",\"role\":\"meta\",\"keepsView\":{revision}}}]");
    }
    if kept.usable() && kept.revision == revision {
        scene.camera_x = kept.x;
        scene.camera_y = kept.y;
        scene.zoom = kept.zoom;
        if !kept.fitted {
            scene.framing = None;
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
