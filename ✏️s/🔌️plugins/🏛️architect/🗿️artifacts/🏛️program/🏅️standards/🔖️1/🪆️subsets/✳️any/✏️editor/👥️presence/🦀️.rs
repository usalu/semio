//! 👥️ Architect presence — shareable live ephemeral state + mutations.
//!
//! 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: peer selection no longer lives
//! here — it broadcasts automatically via the framework's typed `PresenceInteraction` (assembled
//! from the "program" domain's `InteractionState`, zero app code).

use crate::standards::v1::subsets::any::schema::registers::AdjacencyKind;
use pack::snapshot::ArtifactPack;

//#region 🔖️Presence
/// 👥️ Shareable live subset of architect view state (active register, adjacency filter, graph camera).
#[derive(semio_framework_dsl_record_derive::DslRecord, Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_os_kernel::DslArtifact, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value_derive::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase", default)]
#[cfg_attr(test, serde(rename_all = "camelCase", default))]
#[artifact(extension = "architect.presence")]
#[dsl(layout = "lines")]
pub struct ArchitectPresence {
    pub active_register: String,
    pub adjacency_kind_filter: Option<AdjacencyKind>,
    pub graph_camera_x: f64,
    pub graph_camera_y: f64,
    pub graph_camera_zoom: f64,
}

impl store::ArtifactPresenceSnapshot for ArchitectPresence {
    fn decode_presence_native(bytes: &[u8], owner: &mut store::io::control::NativeSnapshotDecodeOwner<'_, '_>) -> semio_framework_value::RetainedWorkOutcome<Self, store::io::control::NativeSnapshotFailure> {
        store::decode_presence_json(bytes, owner)
    }
}

impl Default for ArchitectPresence {
    fn default() -> Self {
        Self { active_register: "elements".into(), adjacency_kind_filter: None, graph_camera_x: 0.0, graph_camera_y: 0.0, graph_camera_zoom: 1.0 }
    }
}

/// 🎯️ Sets the optional adjacency-kind filter to `value`, `None` clearing it — a present edit is how a diff writes an optional field,
/// so clearing the filter stays distinguishable from leaving it alone.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase", default, deny_unknown_fields)]
#[cfg_attr(test, serde(rename_all = "camelCase", default))]
pub struct AdjacencyKindFilterSet {
    pub value: Option<AdjacencyKind>,
}

/// 🔺️ Sparse field diff of the architect presence: each present field is written, the rest of the presence is untouched.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase", default, deny_unknown_fields)]
#[cfg_attr(test, serde(rename_all = "camelCase", default))]
pub struct ArchitectPresenceDiff {
    pub active_register: Option<String>,
    pub adjacency_kind_filter: Option<AdjacencyKindFilterSet>,
    pub graph_camera_x: Option<f64>,
    pub graph_camera_y: Option<f64>,
    pub graph_camera_zoom: Option<f64>,
}

impl protocol::MutationDiff<ArchitectPresence> for ArchitectPresenceDiff {}

impl protocol::ColdMutationDiff<ArchitectPresence> for ArchitectPresenceDiff {
    fn absorb(&mut self, other: Self) {
        if other.active_register.is_some() {
            self.active_register = other.active_register;
        }
        if other.adjacency_kind_filter.is_some() {
            self.adjacency_kind_filter = other.adjacency_kind_filter;
        }
        if other.graph_camera_x.is_some() {
            self.graph_camera_x = other.graph_camera_x;
        }
        if other.graph_camera_y.is_some() {
            self.graph_camera_y = other.graph_camera_y;
        }
        if other.graph_camera_zoom.is_some() {
            self.graph_camera_zoom = other.graph_camera_zoom;
        }
    }

    fn apply(&self, unpublished: &mut ArchitectPresence, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let base = &*unpublished;
        let mut next = base.clone();
        if let Some(value) = &self.active_register {
            next.active_register = value.clone();
        }
        if let Some(filter) = &self.adjacency_kind_filter {
            next.adjacency_kind_filter = filter.value.clone();
        }
        if let Some(value) = self.graph_camera_x {
            next.graph_camera_x = value;
        }
        if let Some(value) = self.graph_camera_y {
            next.graph_camera_y = value;
        }
        if let Some(value) = self.graph_camera_zoom {
            next.graph_camera_zoom = value;
        }
        *unpublished = next;
        Ok(())
    }
}

impl protocol::DiffAlgebra<ArchitectPresence> for ArchitectPresenceDiff {
    fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

impl protocol::ColdDiffAlgebra<ArchitectPresence> for ArchitectPresenceDiff {
    fn inverse(&self, base: &ArchitectPresence) -> Self {
        Self {
            active_register: self.active_register.as_ref().map(|_| base.active_register.clone()),
            adjacency_kind_filter: self.adjacency_kind_filter.as_ref().map(|_| AdjacencyKindFilterSet { value: base.adjacency_kind_filter.clone() }),
            graph_camera_x: self.graph_camera_x.map(|_| base.graph_camera_x),
            graph_camera_y: self.graph_camera_y.map(|_| base.graph_camera_y),
            graph_camera_zoom: self.graph_camera_zoom.map(|_| base.graph_camera_zoom),
        }
    }
}

impl pack::snapshot::ArtifactDsl for ArchitectPresence {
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

impl ArtifactPack for ArchitectPresence {
    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        let inner = store::pack_rt::encode_document(&Self::__dsl_spec(), &self.__dsl_to_record(), options)?;
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1).map_err(|e| store::PackError::from(e.into_value_error()))?;
        Ok(store::semio_format::wrap_binary(&envelope, &inner))
    }
    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        if bytes.is_empty() {
            return Ok(Self::default());
        }
        let (envelope, inner) = store::semio_format::unwrap_binary(bytes).map_err(|e| store::PackError::from(e.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _report) = store::pack_rt::decode_document(&inner, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        if source.byte_len() == 0 {
            return Ok(Self::default());
        }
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
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for ArchitectPresence {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}
//#endregion 🔖️Presence

#[path = "🧬️schema/🧬️mutations/🦀️.rs"]
pub mod mutations;
pub use mutations::*;






