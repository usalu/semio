//! 🎚️ Per-window editor settings of `s.nest.nest3d`: orbit camera, pin on drop, snapping, labels, active tool, section plane and loading step. Never part of the document.

//#region 🔖️Config
/// 🎚️ `Nest3dEditor::Config`. An `orbit_distance` of `0` frames the containers, a `section_axis` other than `x`, `y` or `z` cuts nothing and a `load_step` of `0` shows everything.
#[derive(semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_os_kernel::DslArtifact, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default)]
#[artifact(extension = "nest3dcfg")]
#[artifact(id = "nest.nest3d.config")]
#[dsl(layout = "lines")]
pub struct Nest3dConfig {
    pub orbit_target_x: f64,
    pub orbit_target_y: f64,
    pub orbit_target_z: f64,
    pub orbit_yaw: f64,
    pub orbit_pitch: f64,
    pub orbit_distance: f64,
    pub pin_on_drop: bool,
    pub snapping: bool,
    pub show_labels: bool,
    pub active_tool: String,
    pub section_axis: String,
    pub section_fraction: f64,
    pub load_step: u64,
    pub target_reveal: String,
}

/// 🛠️ The default tool id.
pub const DEFAULT_TOOL: &str = "transform";

impl Default for Nest3dConfig {
    fn default() -> Self {
        Self { orbit_target_x: 0.0, orbit_target_y: 0.0, orbit_target_z: 0.0, orbit_yaw: 0.0, orbit_pitch: 0.0, orbit_distance: 0.0, pin_on_drop: true, snapping: true, show_labels: true, active_tool: DEFAULT_TOOL.into(), section_axis: "none".into(), section_fraction: 0.5, load_step: 0, target_reveal: String::new() }
    }
}

impl store::ConfigRecord for Nest3dConfig {}
//#endregion 🔖️Config

impl pack::snapshot::ArtifactDsl for Nest3dConfig {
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

impl pack::snapshot::ArtifactPack for Nest3dConfig {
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

impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for Nest3dConfig {
    fn reference_snapshot_codec() -> Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>> {
        Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())
    }
}

/// 🔺️ Field-sparse diff of [`Nest3dConfig`]: each field is an optional absolute value.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct Nest3dConfigDiff {
    pub orbit_target_x: Option<f64>,
    pub orbit_target_y: Option<f64>,
    pub orbit_target_z: Option<f64>,
    pub orbit_yaw: Option<f64>,
    pub orbit_pitch: Option<f64>,
    pub orbit_distance: Option<f64>,
    pub pin_on_drop: Option<bool>,
    pub snapping: Option<bool>,
    pub show_labels: Option<bool>,
    pub active_tool: Option<String>,
    pub section_axis: Option<String>,
    pub section_fraction: Option<f64>,
    pub load_step: Option<u64>,
    pub target_reveal: Option<String>,
}

impl protocol::DiffAlgebra<Nest3dConfig> for Nest3dConfigDiff {
    fn is_empty(&self) -> bool {
        self.orbit_target_x.is_none() && self.orbit_target_y.is_none() && self.orbit_target_z.is_none() && self.orbit_yaw.is_none() && self.orbit_pitch.is_none() && self.orbit_distance.is_none() && self.pin_on_drop.is_none() && self.snapping.is_none() && self.show_labels.is_none() && self.active_tool.is_none() && self.section_axis.is_none() && self.section_fraction.is_none() && self.load_step.is_none() && self.target_reveal.is_none()
    }
}

impl protocol::ColdDiffAlgebra<Nest3dConfig> for Nest3dConfigDiff {
    fn inverse(&self, base: &Nest3dConfig) -> Self {
        Self { orbit_target_x: self.orbit_target_x.as_ref().map(|_| base.orbit_target_x.clone()), orbit_target_y: self.orbit_target_y.as_ref().map(|_| base.orbit_target_y.clone()), orbit_target_z: self.orbit_target_z.as_ref().map(|_| base.orbit_target_z.clone()), orbit_yaw: self.orbit_yaw.as_ref().map(|_| base.orbit_yaw.clone()), orbit_pitch: self.orbit_pitch.as_ref().map(|_| base.orbit_pitch.clone()), orbit_distance: self.orbit_distance.as_ref().map(|_| base.orbit_distance.clone()), pin_on_drop: self.pin_on_drop.as_ref().map(|_| base.pin_on_drop.clone()), snapping: self.snapping.as_ref().map(|_| base.snapping.clone()), show_labels: self.show_labels.as_ref().map(|_| base.show_labels.clone()), active_tool: self.active_tool.as_ref().map(|_| base.active_tool.clone()), section_axis: self.section_axis.as_ref().map(|_| base.section_axis.clone()), section_fraction: self.section_fraction.as_ref().map(|_| base.section_fraction.clone()), load_step: self.load_step.as_ref().map(|_| base.load_step.clone()), target_reveal: self.target_reveal.as_ref().map(|_| base.target_reveal.clone()) }
    }
}

impl protocol::MutationDiff<Nest3dConfig> for Nest3dConfigDiff {}

impl protocol::ColdMutationDiff<Nest3dConfig> for Nest3dConfigDiff {
    fn absorb(&mut self, later: Self) {
        if later.orbit_target_x.is_some() {
            self.orbit_target_x = later.orbit_target_x;
        }
        if later.orbit_target_y.is_some() {
            self.orbit_target_y = later.orbit_target_y;
        }
        if later.orbit_target_z.is_some() {
            self.orbit_target_z = later.orbit_target_z;
        }
        if later.orbit_yaw.is_some() {
            self.orbit_yaw = later.orbit_yaw;
        }
        if later.orbit_pitch.is_some() {
            self.orbit_pitch = later.orbit_pitch;
        }
        if later.orbit_distance.is_some() {
            self.orbit_distance = later.orbit_distance;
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
        if later.section_axis.is_some() {
            self.section_axis = later.section_axis;
        }
        if later.section_fraction.is_some() {
            self.section_fraction = later.section_fraction;
        }
        if later.load_step.is_some() {
            self.load_step = later.load_step;
        }
        if later.target_reveal.is_some() {
            self.target_reveal = later.target_reveal;
        }
    }

    fn apply(&self, unpublished: &mut Nest3dConfig, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let mut next = unpublished.clone();
        if let Some(value) = &self.orbit_target_x {
            next.orbit_target_x.clone_from(value);
        }
        if let Some(value) = &self.orbit_target_y {
            next.orbit_target_y.clone_from(value);
        }
        if let Some(value) = &self.orbit_target_z {
            next.orbit_target_z.clone_from(value);
        }
        if let Some(value) = &self.orbit_yaw {
            next.orbit_yaw.clone_from(value);
        }
        if let Some(value) = &self.orbit_pitch {
            next.orbit_pitch.clone_from(value);
        }
        if let Some(value) = &self.orbit_distance {
            next.orbit_distance.clone_from(value);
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
        if let Some(value) = &self.section_axis {
            next.section_axis.clone_from(value);
        }
        if let Some(value) = &self.section_fraction {
            next.section_fraction.clone_from(value);
        }
        if let Some(value) = &self.load_step {
            next.load_step.clone_from(value);
        }
        if let Some(value) = &self.target_reveal {
            next.target_reveal.clone_from(value);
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
