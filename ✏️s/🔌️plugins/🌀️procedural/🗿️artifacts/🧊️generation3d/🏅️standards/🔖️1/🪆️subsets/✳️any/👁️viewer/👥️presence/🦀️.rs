//! 👥️ Generation3dViewPresence — the read-only surface's shareable live ephemeral state.
//!
//! A viewer publishes exactly what a co-viewer needs to follow along: where the read-only preview
//! camera is looking and how it is shading. Hover and selection broadcast on their own through the
//! framework's typed `PresenceInteraction` (declared by `create_generation3d_viewer`'s
//! `.interaction("graph")`), so they are deliberately absent here — the surface stores neither.
//! MUST NOT import anything from the sibling `✏️editor` module (`policyViewerPurityBreaches`).
#![allow(clippy::result_large_err)]
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

use semio_s_artifact_procedural_3d_viewer_config::Generation3dViewCamera;
use semio_framework_value_derive::{FromValue, ToValue};
use pack::snapshot::ArtifactPack;

//#region 🔖️Presence
/// 👥️ Shareable live subset of the read-only 3d preview surface.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_os_kernel::DslArtifact, semio_framework_value::RetireOwned, semio_framework_value_derive::NativeReceive)]
#[value(rename_all = "camelCase", default)]
#[artifact(extension = "generation3dview.presence")]
#[dsl(layout = "lines")]
pub struct Generation3dViewPresence {
    /// 📷️ The 3D preview viewport camera this viewer is looking through.
    #[dsl(block)]
    pub preview_camera: Generation3dViewCamera,
    /// 👁️ Preview shading mode.
    pub show_mode: String,
}

impl Default for Generation3dViewPresence {
    fn default() -> Self {
        Self { preview_camera: Generation3dViewCamera::default(), show_mode: "shaded".into() }
    }
}

/// 🫴️ Native presence snapshot — the framework's generic codec carries it.
impl store::ArtifactPresenceSnapshot for Generation3dViewPresence {
    fn decode_presence_native(bytes: &[u8], owner: &mut store::io::control::NativeSnapshotDecodeOwner<'_, '_>) -> semio_framework_value::RetainedWorkOutcome<Self, store::io::control::NativeSnapshotFailure> {
        store::decode_presence_json(bytes, owner)
    }
}


impl pack::snapshot::ArtifactDsl for Generation3dViewPresence {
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

impl ArtifactPack for Generation3dViewPresence {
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
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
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
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _report) = store::pack_rt::decode_document_from_source(&inner, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> {
        Some(Self::__dsl_spec())
    }
}
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for Generation3dViewPresence {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}
//#endregion 🔖️Presence

#[path = "🧬️schema/🧬️mutations/🦀️.rs"]
mod mutations;
pub use mutations::*;

#[path = "🚪️io/🦀️.rs"]
pub mod io;

/// 🩹 Owned-field diff of [`Generation3dViewPresence`]: exactly the fields a leaf sets.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue)]
#[value(rename_all = "camelCase", default)]
pub struct Generation3dViewPresencePatch {
    pub preview_camera: Option<Generation3dViewCamera>,
    pub show_mode: Option<String>,
}

impl protocol::MutationDiff<Generation3dViewPresence> for Generation3dViewPresencePatch {}

impl protocol::ColdMutationDiff<Generation3dViewPresence> for Generation3dViewPresencePatch {
    fn absorb(&mut self, other: Self) {
        self.preview_camera = other.preview_camera.or_else(|| self.preview_camera.take());
        self.show_mode = other.show_mode.or_else(|| self.show_mode.take());
    }

    fn apply(&self, unpublished: &mut Generation3dViewPresence, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let base = &*unpublished;
        *unpublished = Generation3dViewPresence {
            preview_camera: self.preview_camera.clone().unwrap_or_else(|| base.preview_camera.clone()),
            show_mode: self.show_mode.clone().unwrap_or_else(|| base.show_mode.clone()),
            ..base.clone()
        };
        Ok(())
    }
}

impl protocol::DiffAlgebra<Generation3dViewPresence> for Generation3dViewPresencePatch {
    fn is_empty(&self) -> bool {
        self.preview_camera.is_none() && self.show_mode.is_none()
    }
}

impl protocol::ColdDiffAlgebra<Generation3dViewPresence> for Generation3dViewPresencePatch {
    fn inverse(&self, base: &Generation3dViewPresence) -> Self {
        Self {
            preview_camera: self.preview_camera.as_ref().map(|_| base.preview_camera.clone()),
            show_mode: self.show_mode.as_ref().map(|_| base.show_mode.clone()),
        }
    }
}

#[path = "🧬️schema/🦀️.rs"]
pub mod schema;
