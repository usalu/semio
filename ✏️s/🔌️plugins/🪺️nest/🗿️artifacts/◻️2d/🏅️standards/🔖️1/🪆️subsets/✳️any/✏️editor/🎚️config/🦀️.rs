//! 🎚️ Per-window editor settings of `s.nest.nest2d`: camera, pin on drop, snapping, labels and the active tool. Never part of the document.

//#region 🔖️Config
/// 🎚️ `Nest2dEditor::Config`.
#[derive(semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_os_kernel::DslArtifact, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default)]
#[artifact(extension = "nest2dcfg")]
#[artifact(id = "nest.nest2d.config")]
#[dsl(layout = "lines")]
pub struct Nest2dConfig {
    pub camera_x: f64,
    pub camera_y: f64,
    pub camera_zoom: f64,
    pub pin_on_drop: bool,
    pub snapping: bool,
    pub show_labels: bool,
    pub active_tool: String,
}

/// 🛠️ The default tool id.
pub const DEFAULT_TOOL: &str = "transform";

impl Default for Nest2dConfig {
    fn default() -> Self {
        Self { camera_x: 0.0, camera_y: 0.0, camera_zoom: 1.0, pin_on_drop: true, snapping: true, show_labels: true, active_tool: DEFAULT_TOOL.into() }
    }
}

impl store::ConfigRecord for Nest2dConfig {}
//#endregion 🔖️Config

impl pack::snapshot::ArtifactDsl for Nest2dConfig {
    const EXTENSION: &'static str = Self::__DSL_EXTENSION;
    fn envelope_id() -> &'static str {
        Self::__DSL_ENVELOPE_ID
    }
    fn parse_dsl(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let body = match store::semio_format::split_text_preamble(text) {
            Ok((_, rest)) => rest,
            Err(_) => text,
        };
        if body.trim().is_empty() {
            return Ok(Self::default());
        }
        let record = semio_framework_dsl_record::parse(body, &Self::__dsl_spec(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Document })?;
        Self::__dsl_from_record(&record)
    }
    fn print_dsl(&self) -> String {
        let body = semio_framework_dsl_record::print(&self.__dsl_to_record(), &Self::__dsl_spec(), semio_framework_dsl_record::JoinMode::Document);
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Dsl, 1).expect("valid envelope_id");
        store::semio_format::wrap_text(&envelope, &body)
    }
}

impl pack::snapshot::ArtifactPack for Nest2dConfig {
    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        let inner = store::pack_rt::encode_document(&Self::__dsl_spec(), &self.__dsl_to_record(), options)?;
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1).map_err(|error| store::PackError::from(error.into_value_error()))?;
        Ok(store::semio_format::wrap_binary(&envelope, &inner))
    }
    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        if bytes.is_empty() {
            return Ok(Self::default());
        }
        let (envelope, inner) = store::semio_format::unwrap_binary(bytes).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {0}.pack v1, got {1} / Pack-Umschlag passt nicht: erwartet {0}.pack v1, erhalten {1}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _report) = store::pack_rt::decode_document(&inner, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        if source.byte_len() == 0 {
            return Ok(Self::default());
        }
        let (envelope, inner) = store::semio_format::unwrap_binary_source(source).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {0}.pack v1, got {1} / Pack-Umschlag passt nicht: erwartet {0}.pack v1, erhalten {1}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _report) = store::pack_rt::decode_document_from_source(&inner, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> {
        Some(Self::__dsl_spec())
    }
}

impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for Nest2dConfig {
    fn reference_snapshot_codec() -> Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>> {
        Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())
    }
}

/// 🔺️ Field-sparse diff of [`Nest2dConfig`]: each field is an optional absolute value.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct Nest2dConfigDiff {
    pub camera_x: Option<f64>,
    pub camera_y: Option<f64>,
    pub camera_zoom: Option<f64>,
    pub pin_on_drop: Option<bool>,
    pub snapping: Option<bool>,
    pub show_labels: Option<bool>,
    pub active_tool: Option<String>,
}

impl protocol::DiffAlgebra<Nest2dConfig> for Nest2dConfigDiff {
    fn is_empty(&self) -> bool {
        self.camera_x.is_none() && self.camera_y.is_none() && self.camera_zoom.is_none() && self.pin_on_drop.is_none() && self.snapping.is_none() && self.show_labels.is_none() && self.active_tool.is_none()
    }
}

impl protocol::ColdDiffAlgebra<Nest2dConfig> for Nest2dConfigDiff {
    fn inverse(&self, base: &Nest2dConfig) -> Self {
        Self { camera_x: self.camera_x.as_ref().map(|_| base.camera_x.clone()), camera_y: self.camera_y.as_ref().map(|_| base.camera_y.clone()), camera_zoom: self.camera_zoom.as_ref().map(|_| base.camera_zoom.clone()), pin_on_drop: self.pin_on_drop.as_ref().map(|_| base.pin_on_drop.clone()), snapping: self.snapping.as_ref().map(|_| base.snapping.clone()), show_labels: self.show_labels.as_ref().map(|_| base.show_labels.clone()), active_tool: self.active_tool.as_ref().map(|_| base.active_tool.clone()) }
    }
}

impl protocol::MutationDiff<Nest2dConfig> for Nest2dConfigDiff {}

impl protocol::ColdMutationDiff<Nest2dConfig> for Nest2dConfigDiff {
    fn absorb(&mut self, later: Self) {
        if later.camera_x.is_some() {
            self.camera_x = later.camera_x;
        }
        if later.camera_y.is_some() {
            self.camera_y = later.camera_y;
        }
        if later.camera_zoom.is_some() {
            self.camera_zoom = later.camera_zoom;
        }
        if later.pin_on_drop.is_some() {
            self.pin_on_drop = later.pin_on_drop;
        }
        if later.snapping.is_some() {
            self.snapping = later.snapping;
        }
        if later.show_labels.is_some() {
            self.show_labels = later.show_labels;
        }
        if later.active_tool.is_some() {
            self.active_tool = later.active_tool;
        }
    }

    fn apply(&self, unpublished: &mut Nest2dConfig, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let mut next = unpublished.clone();
        if let Some(value) = &self.camera_x {
            next.camera_x.clone_from(value);
        }
        if let Some(value) = &self.camera_y {
            next.camera_y.clone_from(value);
        }
        if let Some(value) = &self.camera_zoom {
            next.camera_zoom.clone_from(value);
        }
        if let Some(value) = &self.pin_on_drop {
            next.pin_on_drop.clone_from(value);
        }
        if let Some(value) = &self.snapping {
            next.snapping.clone_from(value);
        }
        if let Some(value) = &self.show_labels {
            next.show_labels.clone_from(value);
        }
        if let Some(value) = &self.active_tool {
            next.active_tool.clone_from(value);
        }
        *unpublished = next;
        Ok(())
    }
}

#[path = "🧬️schema/🧬️mutations/🦀️.rs"]
pub mod mutations;
pub use mutations::*;

#[path = "🚪️io/🦀️.rs"]
pub mod io;

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
