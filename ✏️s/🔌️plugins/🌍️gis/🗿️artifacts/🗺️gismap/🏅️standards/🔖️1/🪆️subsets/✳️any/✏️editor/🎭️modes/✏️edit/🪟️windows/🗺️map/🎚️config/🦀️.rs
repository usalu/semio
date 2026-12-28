//! 🎚️ Persisted local configuration for one exact GIS Map window.
//!
//! Session-only but real, undoable config: it round-trips through the config `ArtifactStore` exactly
//! like document content, with a true `backwards` per operation. Nothing here is document state — the
//! map's positions/routes/regions live in `crate`.

use semio_framework_value_derive::{FromValue, ToValue};
#[cfg(test)]
use serde::{Deserialize, Serialize};

/// 🗺️ Ordered per-layer map retained by value across window-config clones.
pub type LayerMap<V> = semio_framework_value::retained_clone::ordered_map::RetainedOrderedMap<String, V>;

/// 🪟️ Id of the play app's one map window kind; the window config is the first owner so the config does not reach back into the window module.
pub const GIS2D_PLAY_WINDOW_MAIN: &str = "gis2d-main";

//#region 🔖️Config
/// 🧮️ One Map window's per-layer visibility/stroke-weight, camera, and render/vector/LOD
/// mode. Layer AND feature selection/hover/method/mode moved to the framework-owned
/// `"features"` interaction domain (ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM) —
/// read via `InteractionView::selection("features")`/`.hover("features", "pointer")`, never stored
/// here again. Per-layer maps are `BTreeMap` (not `HashMap`) because the DSL derive only binds
/// string-keyed maps through `dsl_schema::Shape::Map`'s `BTreeMap<String, V>` case.
#[derive(semio_framework_dsl_record_derive::DslRecord, Clone, Debug, PartialEq, semio_os_kernel::DslArtifact, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[cfg_attr(test, derive(Serialize, Deserialize))]
#[cfg_attr(test, serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
#[artifact(extension = "mapwindowcfg")]
#[artifact(id = "gis.mapwindowcfg")]
#[dsl(layout = "lines")]
pub struct MapWindowConfig {
    /// 👁️ Per-layer visibility; a missing entry defaults to visible.
    #[dsl(block)]
    pub layer_visibility: LayerMap<bool>,
    /// 🎥️ The free/live map camera (`{x,y,zoom}` JSON).
    pub camera_json: String,
    /// 🖼️ `"image" | "vector" | "combined"`.
    pub render_mode: String,
    /// 🎨️ `"colored" | "figureGround" | "invertedFigure"`.
    pub vector_style: String,
    /// 🔽️ Active LOD tier id.
    pub lod_mode: String,
    /// 👁️ Per-layer stroke-weight multiplier; a missing entry defaults to `1.0`.
    #[dsl(block)]
    pub layer_stroke_scale: LayerMap<f64>,
    /// ↕️ Overlay layer ids bottom to top; empty keeps the map policy's declared order.
    pub layer_order: Vec<String>,
    /// 🧲️ Whether drawn and dragged vertices stay where they are put instead of snapping to nearby ones.
    pub free_placement: bool,
    /// 📊️ The feature table's filter, order and page as JSON; empty is the default view.
    pub table_view: String,
}

//#region 🔖️ArtifactCodec
/// 📜️ Handcrafted ArtifactDsl (P6): uses this type's `__dsl_*` helpers + parse/print, not derive emission.
impl pack::snapshot::ArtifactDsl for MapWindowConfig {
    const EXTENSION: &'static str = Self::__DSL_EXTENSION;
    fn envelope_id() -> &'static str {
        Self::__DSL_ENVELOPE_ID
    }
    fn parse_dsl(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let body = match store::semio_format::split_text_preamble(text) {
            Ok((_, rest)) => rest,
            Err(_) => text,
        };
        let record = semio_framework_dsl_record::parse(body, &Self::__dsl_spec(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Document })?;
        Self::__dsl_from_record(&record)
    }
    fn print_dsl(&self) -> String {
        let body = semio_framework_dsl_record::print(&self.__dsl_to_record(), &Self::__dsl_spec(), semio_framework_dsl_record::JoinMode::Document);
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Dsl, 1).expect("valid envelope_id");
        store::semio_format::wrap_text(&envelope, &body)
    }
}

/// 📦️ Handcrafted ArtifactPack (P6): envelope-wrapped pack body via `__dsl_*` record lowering.
impl pack::snapshot::ArtifactPack for MapWindowConfig {
    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        let inner = store::pack_rt::encode_document(&Self::__dsl_spec(), &self.__dsl_to_record(), options)?;
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1).map_err(|e| store::PackError::from(e.into_value_error()))?;
        Ok(store::semio_format::wrap_binary(&envelope, &inner))
    }
    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, inner) = store::semio_format::unwrap_binary(bytes).map_err(|e| store::PackError::from(e.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _report) = store::pack_rt::decode_document(&inner, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, inner) = store::semio_format::unwrap_binary_source(source).map_err(|e| store::PackError::from(e.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _report) = store::pack_rt::decode_document_from_source(&inner, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> {
        Some(Self::__dsl_spec())
    }
}
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for MapWindowConfig {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}

//#endregion 🔖️ArtifactCodec

fn default_gis2d_camera_json() -> String {
    r#"{"x":0,"y":0,"zoom":1}"#.into()
}

fn default_gis2d_render_mode() -> String {
    "combined".into()
}

fn default_gis2d_vector_style() -> String {
    "colored".into()
}

impl Default for MapWindowConfig {
    fn default() -> Self {
        Self {
            layer_visibility: LayerMap::new(),
            camera_json: default_gis2d_camera_json(),
            render_mode: default_gis2d_render_mode(),
            vector_style: default_gis2d_vector_style(),
            lod_mode: "automatic".into(),
            layer_stroke_scale: LayerMap::new(),
            layer_order: Vec::new(),
            free_placement: false,
            table_view: String::new(),
        }
    }
}

impl store::ConfigRecord for MapWindowConfig {}

#[path = "🫴️receiving/🦀️.rs"]
mod receiving;

pub struct MapWindowConfigOwner;

impl semio_plugin::WindowConfigOwner for MapWindowConfigOwner {
    fn initial_state_demands()->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{Ok(semio_framework_value::RetirementDemand{copy_bytes:2*std::mem::size_of::<Self::State>(),depth:1,..Default::default()})}
    fn initial_state(grant:semio_framework_value::RetainedCloneGrant)->Result<(Self::State,semio_framework_value::RetainedCloneProgress),semio_framework_value::ValueError>{let d=Self::initial_state_demands()?;if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,d){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original window config birth is not funded"))}Ok((Self::State::default(),semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))}
    fn initial_state_pack_source(state:&Self::State)->Result<(&dyn semio_framework_dsl_record::native_encoding::FieldProjectionSource,semio_framework_dsl_record::BorrowedRecordSpec),semio_framework_value::ValueError>{Ok((state,<Self::State as semio_framework_dsl_record::BorrowedDslRecord>::RECORD))}
    const WINDOW_KIND_ID: &'static str = GIS2D_PLAY_WINDOW_MAIN;
    const SCHEMA: &'static str = "gis.mapwindowcfg";
    const MAXIMUM_PUBLICATION_BYTES: usize = 65_536;
    type State = MapWindowConfig;
    type Mutation = MapWindowConfigMutation;
    type Edit = store::snapshot_clone_preparation::ConfigApplyEdit<MapWindowConfig, MapWindowConfigMutation>;
    const MAXIMUM_PREPARATION_DEPTH: usize = 64;
    fn native_pair_demands() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { Ok(semio_plugin::window_config_native_pair_demands::<Self::State>()) }
    fn admit_native_pair(pack: &[u8], spr: &[u8], pack_limits: protocol::PackLimits, history_limits: store::os_store::codec_registry::native_snapshot::OriginalArtifactHistoryReadLimits, native: &mut semio_framework_value::NativeDecodeControl<'_>, grant: semio_framework_value::RetainedCloneGrant, output: &mut Option<Box<dyn semio_plugin::WindowConfigNativePairReceiving<Self::State>>>) -> Result<semio_framework_value::RetainedCloneProgress, store::os_store::codec_registry::native_snapshot::OriginalArtifactPairFailure> {
        semio_plugin::admit_window_config_native_pair::<Self::State>(pack, spr, pack_limits, history_limits, native, grant, output)
    }
    fn native_operation_wire() -> store::os_store::ArtifactOperationWire<Self::Mutation> { store::os_store::ArtifactOperationWire::canonical().with_original_binary_receiving() }
    fn build_retained_edit() -> std::sync::Arc<Self::Edit> {
        std::sync::Arc::new(store::snapshot_clone_preparation::ConfigApplyEdit::new())
    }
    fn preparation_source_birth() -> semio_framework_value::retained_clone::RetainedCloneBirthDemand { semio_plugin::bounded_window_config_preparation_source_birth::<Self>() }
    fn build_store_owners(grant: semio_framework_value::RetainedCloneGrant) -> Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::State, Self::Mutation>, semio_framework_value::RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::State, Self::Mutation>> { semio_plugin::bounded_window_config_store_owners::<Self>(grant) }
    fn build_one_item_preparation_factory() -> std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::State, Self::Mutation>> { store::cold_mutation_apply_preparation_factory::<MapWindowConfig, MapWindowConfigMutation>() }
    fn store_disposer_birth() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { semio_plugin::bounded_window_config_store_disposer_birth::<Self>() }
    fn build_store_disposer() -> Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ConfigStore<Self::State, Self::Mutation>>> { semio_plugin::bounded_window_config_store_disposer::<Self>() }
}

pub fn register(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), semio_plugin::Fault> {
    registry.register::<MapWindowConfigOwner>()
}

pub fn from_snapshot(snapshot: Option<&semio_plugin::WindowConfigSnapshot>) -> MapWindowConfig {
    snapshot
        .filter(|snapshot| snapshot.window_kind_id() == GIS2D_PLAY_WINDOW_MAIN)
        .and_then(|snapshot| snapshot.get::<MapWindowConfigOwner>())
        .cloned()
        .unwrap_or_default()
}

pub fn current<C>(view: &semio_plugin::ConfigView<'_, C>) -> MapWindowConfig {
    from_snapshot(view.window)
}

pub fn addressed(view: &semio_plugin::ViewModel, mutation: MapWindowConfigMutation) -> Result<semio_plugin::WindowConfigMutation, semio_plugin::Fault> {
    let id = view.window_id.as_deref().ok_or_else(|| semio_plugin::Fault::from("gis-map-window-required"))?;
    let kind = view
        .window_instances
        .iter()
        .find(|window| window.id == id)
        .map(|window| window.window_kind_id.as_str())
        .ok_or_else(|| semio_plugin::Fault::from("gis-map-window-stale"))?;
    if kind != GIS2D_PLAY_WINDOW_MAIN {
        return Err(semio_plugin::Fault::from("gis-map-window-kind-required"));
    }
    Ok(semio_plugin::WindowConfigMutation::of::<MapWindowConfigOwner>(id, mutation))
}

/// ⭕️ Decodes a present nullable field while omission remains an error.
#[cfg(test)]
pub fn required_nullable<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    <Option<T> as Deserialize>::deserialize(deserializer)
}

/// 👁️ Whether a map layer is currently shown; a layer with no explicit entry defaults to visible.
pub fn layer_visible(cfg: &MapWindowConfig, layer_id: &str) -> bool {
    cfg.layer_visibility.get(layer_id).copied().unwrap_or(true)
}
//#endregion 🔖️Config

//#region 🔖️ConfigOperations
#[path = "🧬️schema/🔺️diff/🦀️.rs"]
mod configuration_diff;
pub use configuration_diff::{MapWindowConfigDelta, MapWindowConfigDiff};

#[path = "🧬️schema/🧬️mutations/🦀️.rs"]
pub mod mutations;
pub use mutations::*;

//#region 🔖️OpCodec
impl protocol::OpText for MapWindowConfigMutation {
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        semio_framework_dsl_record::variants_text::parse_op(line)
    }
    fn print_op(&self) -> String {
        semio_framework_dsl_record::variants_text::print_op(self)
    }
}

impl protocol::OpBinary for MapWindowConfigMutation {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        dsl::variants_binary::encode_op(self)
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        dsl::variants_binary::decode_op(bytes)
    }
}

dsl::original_ordinal_operation_receiving!(MapWindowConfigMutation);

//#endregion 🔖️OpCodec

//#endregion 🔖️ConfigOperations

//#region 🧪️Tests


#[cfg(test)]
#[path = "🧪️tests/📥️reload/🦀️.rs"]
mod reload_tests;

#[cfg(test)]
#[path = "🧪️tests/🧬️direct/🦀️.rs"]
pub mod direct_mutation_tests;

//#endregion 🧪️Tests



#[cfg(test)]
#[test]
fn bounded_store_disposer_birth_matches_layout() {
    type Owner = MapWindowConfigOwner;
    let law: serde_json::Value = serde_json::from_str(include_str!("disposer-birth.json")).expect("neutral disposer birth law");
    let demand = <Owner as semio_plugin::WindowConfigOwner>::store_disposer_birth().expect("explicit bounded disposer birth");
    let disposer = <Owner as semio_plugin::WindowConfigOwner>::build_store_disposer();
    assert_eq!(demand.capacity_bytes, std::alloc::Layout::for_value(disposer.as_ref()).size());
    assert_eq!(demand.depth, law["depth"].as_u64().unwrap() as usize);
    assert_eq!(demand.copy_bytes, law["copyBytes"].as_u64().unwrap() as usize);
    assert_eq!(demand.release_bytes, law["releaseBytes"].as_u64().unwrap() as usize);
}
