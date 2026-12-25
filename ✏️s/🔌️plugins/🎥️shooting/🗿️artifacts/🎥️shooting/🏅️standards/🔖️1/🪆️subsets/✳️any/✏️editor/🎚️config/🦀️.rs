//! 🧮️ Shooting play app — view state (`ShootingConfig`) and its operation enum
//! (`ShootingConfigMutation`).
//!
//! This is APP state, not document state: it lives at app level rather than under `🗿️artifacts/`
//! because nothing in it survives into the `.shooting` document. It still round-trips through a real
//! `ArtifactStore` (with a real `backwards`), so selection/camera/utility edits are VCS'd exactly like
//! document content.

use crate::ShootingCamera;
#[cfg(test)]
use protocol::Mutation;

//#region 🔖️Config
/// 🧮️ B1: shooting's real `ArtifactApp::Config` — the pure-trait pilot's config artifact. Absorbs
/// both the old sticky `ActionArgDef` defaults (`default_shot_format`/`shape`/`default_asset_format`)
/// AND everything that used to live in an app-struct `RefCell` runtime (selection, hover, selection
/// method, center-model toggle, fit-revision counter, camera draft label, and the free/live viewport
/// camera) — session-only view state now round-trips through the config `ArtifactStore` exactly like
/// document content, with a real `backwards` per [`ShootingConfigMutation`] instead of never being
/// VCS'd at all. OS-owned locale and active utility are read from the projected `ViewModel`.
#[derive(semio_framework_dsl_record_derive::DslRecord, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_os_kernel::DslArtifact, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[derive(semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default)]
#[artifact(extension = "shooting.config")]
#[artifact(id = "shooting.config")]
#[dsl(layout = "lines")]
pub struct ShootingConfig {
    /// 🖼️ Mirrors `addShot`'s `format` `ActionArgDef` default (`"svg"`).
    pub default_shot_format: String,
    /// 🖼️ Mirrors `addShot`'s `shape` `ActionArgDef` default (`"rectangle"`).
    pub default_shot_shape: String,
    /// 🧱️ Mirrors `addAsset`'s `format` `ActionArgDef` default (`"glb"`).
    pub default_asset_format: String,
    /// 👁️ Selected shot ids (gallery/document-tree multi-select) — genuinely app-specific, NOT part of
    /// the framework-owned `"assets"` interaction domain (ticket
    /// 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM): asset selection/hover dissolved into that
    /// domain, but shots have no world-3d pick/marquee/hover surface of their own, so shot selection
    /// stays a plain config field, set via [`ShootingConfigMutation::SetShotSelection`].
    pub selected_shot_ids: Vec<String>,
    /// 👁️ "Center model in viewport" toggle.
    pub center_model: bool,
    /// 👁️ Bumped to ask the scene window to frame anew; the top bit records that the user has posed the camera since.
    pub fit_revision: u32,
    /// 🎥️ The free/live viewport camera — session-only, never a document field.
    #[dsl(block)]
    pub camera: ShootingCamera,
}

//#region 🔖️ArtifactCodec
/// 📜️ Handcrafted ArtifactDsl (P6): uses this type's `__dsl_*` helpers + parse/print, not derive emission.
impl pack::snapshot::ArtifactDsl for ShootingConfig {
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
impl pack::snapshot::ArtifactPack for ShootingConfig {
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
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for ShootingConfig {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}

//#endregion 🔖️ArtifactCodec

impl Default for ShootingConfig {
    fn default() -> Self {
        Self {
            default_shot_format: "svg".into(),
            default_shot_shape: "rectangle".into(),
            default_asset_format: "glb".into(),
            selected_shot_ids: Vec::new(),
            center_model: true,
            fit_revision: 0,
            camera: ShootingCamera::default(),
        }
    }
}

impl store::ConfigRecord for ShootingConfig {}
//#endregion 🔖️Config

#[path = "🧬️schema/🔺️diff/🦀️.rs"]
mod diff;
pub use diff::ShootingConfigDiff;
#[path = "🧬️schema/🧬️mutations/🦀️.rs"]
mod mutations;
pub use mutations::*;

//#region 🧪️Tests

//#endregion 🧪️Tests




