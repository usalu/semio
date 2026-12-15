//! 🖱️ Ephemeral drag state for one concrete Wires canvas.

#[cfg(test)]
use protocol::Mutation;

/// 🖱️ The frozen viewport and total pointer span held by one canvas drag.
#[derive(semio_framework_dsl_record_derive::DslRecord, Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_os_kernel::DslArtifact)]
#[value(rename_all = "camelCase", default)]
#[artifact(extension = "reasoning.wirescanvastransient")]
#[artifact(id = "wires.canvas-window-transient")]
#[dsl(layout = "lines")]
pub struct WiresCanvasTransient {
    pub drag_node_id: Option<String>,
    pub drag_start_x: f64,
    pub drag_start_y: f64,
    pub drag_last_x: f64,
    pub drag_last_y: f64,
    pub drag_zoom: f64,
}

//#region 🔖️ArtifactCodec
/// 📜️ Handcrafted ArtifactDsl (P6): uses this type's `__dsl_*` helpers + parse/print, not derive emission.
impl pack::snapshot::ArtifactDsl for WiresCanvasTransient {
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
impl pack::snapshot::ArtifactPack for WiresCanvasTransient {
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
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for WiresCanvasTransient {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}

//#endregion 🔖️ArtifactCodec

impl Default for WiresCanvasTransient {
    fn default() -> Self {
        Self { drag_node_id: None, drag_start_x: 0.0, drag_start_y: 0.0, drag_last_x: 0.0, drag_last_y: 0.0, drag_zoom: 1.0 }
    }
}

#[path = "🧬️schema/🧬️mutations/🦀️.rs"]
mod mutations;
pub use mutations::*;

semio_framework_value::artifact_retire_struct!(WiresCanvasTransient { drag_node_id, drag_start_x, drag_start_y, drag_last_x, drag_last_y, drag_zoom });
semio_framework_value::artifact_retire_struct!(SetDrag { node_id, start_x, start_y, last_x, last_y, zoom });

const WIRES_CANVAS_TRANSIENT_FIXED_BYTES: usize = 5 * size_of::<f64>() + 32;

fn wires_canvas_transient_footprint(mutation: &WiresCanvasTransientMutation) -> Result<store::os_store::one_item::ArtifactStoreOneItemFootprint, String> {
    let WiresCanvasTransientMutation::SetDrag(value) = mutation;
    if !value.start_x.is_finite() || !value.start_y.is_finite() || !value.last_x.is_finite() || !value.last_y.is_finite() || !value.zoom.is_finite() || value.zoom <= 0.0 {
        return Err("Wires canvas drag contains a non-finite coordinate or invalid zoom".into());
    }
    let retained_bytes = WIRES_CANVAS_TRANSIENT_FIXED_BYTES.checked_add(value.node_id.as_ref().map_or(0, String::len)).ok_or_else(|| "Wires canvas drag footprint overflowed".to_string())?;
    let footprint = store::os_store::one_item::ArtifactStoreOneItemFootprint::for_ephemeral_item(retained_bytes);
    footprint.is_admissible().then_some(footprint).ok_or_else(|| "Wires canvas drag exceeds its retained publication envelope".into())
}

fn wires_canvas_transient_transfer(mutation: WiresCanvasTransientMutation) -> WiresCanvasTransient {
    let WiresCanvasTransientMutation::SetDrag(value) = mutation;
    WiresCanvasTransient { drag_node_id: value.node_id, drag_start_x: value.start_x, drag_start_y: value.start_y, drag_last_x: value.last_x, drag_last_y: value.last_y, drag_zoom: value.zoom }
}

//#region 🧪️Tests

//#endregion 🧪️Tests



/// 🪟️ The concrete canvas owns its drag lifecycle independently of document/config streams.
pub struct WiresCanvasTransientOwner;

impl semio_plugin::WindowTransientOwner for WiresCanvasTransientOwner {
    const WINDOW_KIND_ID: &'static str = crate::editor::wires::modes::edit::windows::canvas::WIRES_PLAY_WINDOW_CANVAS;
    type State = WiresCanvasTransient;
    type Mutation = WiresCanvasTransientMutation;

    fn owners_birth_demands()->semio_framework_value::RetirementDemand{semio_plugin::transfer_owners_birth_demands::<Self::State,Self::Mutation>()}
    fn build_owners() -> semio_plugin::WindowTransientOwnerBundle<Self::State, Self::Mutation> {
        let state = std::sync::Arc::new(semio_framework_value::OwnedValueRetirementFactory::<Self::State>::default());
        let mutation = std::sync::Arc::new(semio_framework_value::OwnedValueRetirementFactory::<Self::Mutation>::default());
        let preparation = std::sync::Arc::new(store::ArtifactEphemeralTransferPreparationFactory::new(wires_canvas_transient_footprint, wires_canvas_transient_transfer, state.clone(), mutation.clone()));
        semio_plugin::WindowTransientOwnerBundle::new(preparation, state, mutation)
    }
}

//#region 🪢️TaxonomyMounts
#[path = "🧬️schema/🦀️.rs"]
pub mod schema;
//#endregion 🪢️TaxonomyMounts

#[path = "🚪️io/🦀️.rs"]
pub mod io;
