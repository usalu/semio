//! 🎚️ Generation3d viewer — the read-only surface's OWN persisted view state
//! (`Generation3dViewConfig`) and its authored mutation aggregate (`🧬️schema/🧬️mutations`).
//!
//! A viewer's `handle` returns `ViewEmit`, whose only mutation lane is this config — so show mode,
//! LOD, preview camera and sun are exactly the state a read-only surface may own, and nothing here
//! can ever reach the document. Hover/selection are deliberately ABSENT: they are the framework's
//! own `graph` interaction domain (`create_generation3d_viewer`'s `.interaction(...)`), read through
//! `InteractionView`, never stored by the app.
//!
//! Unlike the sibling surface's own hand-written config aggregate (whose `DESCRIPTORS` name leaf
//! directories that do not exist), every variant below is a REAL authored leaf directory under
//! `🧬️schema/🧬️mutations/`, so `dsl::Mutations`'s leaf-ownership check (`provenance.mutation_root ==
//! scope.mutation_root`, `descriptor.owner` an immediate child of the aggregate's mutation root)
//! holds by construction. MUST NOT import anything from the sibling `✏️editor` module
//! (`policyViewerPurityBreaches`).
#![allow(clippy::result_large_err)]
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️ViewCamera
/// 📷️ The read-only preview viewport camera — orbit/pan/zoom write the whole facet at once, the
/// way a viewport camera is never meaningfully set one field at a time.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value_derive::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default)]
pub struct Generation3dViewCamera {
    #[value(default = "default_view_camera_position")]
    #[dsl(coord)]
    pub position: [f64; 3],
    #[value(default = "default_view_camera_target")]
    #[dsl(coord)]
    pub target: [f64; 3],
    #[value(default = "default_view_camera_fov")]
    pub fov: f64,
}

impl Default for Generation3dViewCamera {
    fn default() -> Self {
        Self { position: default_view_camera_position(), target: default_view_camera_target(), fov: default_view_camera_fov() }
    }
}

impl semio_framework_value_native_owned::native_decoding::owned::NativeDefaultValue for Generation3dViewCamera {
    fn default_demand() -> semio_framework_value::RetirementDemand {
        semio_framework_value::RetirementDemand { copy_bytes: 2 * std::mem::size_of::<Self>(), depth: 1, ..Default::default() }
    }
    fn default_work_demand()->Result<u64,::semio_framework_value::ValueError>{Ok(1)}
fn admit_default<'reply>(output:&mut Option<Self>,effect:&mut ::semio_framework_value::RetainedAllocationEffect<'_>,reply: ::semio_framework_value_native_owned::native_decoding::OriginalEffectReply<'reply,::semio_framework_value::RetainedCloneStep,::semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary>)->Result<::semio_framework_value_native_owned::native_decoding::OriginalEffectReplyComplete<'reply,::semio_framework_value::RetainedCloneStep,::semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary>,::semio_framework_value::ValueError>{::semio_framework_value_native_owned::native_decoding::owned::native_admit_default(output,<Self as ::semio_framework_value_native_owned::native_decoding::owned::NativeDefaultValue>::default_demand(),||Self::default(),effect,reply)}
fn recover_default<'reply>(_:&mut Option<Self>,_:&mut ::semio_framework_value::RetainedAllocationEffect<'_>,reply: ::semio_framework_value_native_owned::native_decoding::OriginalEffectReply<'reply,::semio_framework_value::RetainedCloneStep,::semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary>)->Result<::semio_framework_value_native_owned::native_decoding::OriginalEffectReplyComplete<'reply,::semio_framework_value::RetainedCloneStep,::semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary>,::semio_framework_value::ValueError>{Ok(reply.pending())}
}

impl semio_framework_value_native_owned::native_decoding::owned::NativeDefault for Generation3dViewCamera {
    type Cursor = semio_framework_value_native_owned::native_decoding::owned::NativeDefaultValueCursor<Self>;
    fn default_cursor() -> Self::Cursor {
        semio_framework_value_native_owned::native_decoding::owned::NativeDefaultValueCursor::new()
    }
}

pub fn default_view_camera_position() -> [f64; 3] {
    [4.0, -4.0, 3.0]
}

pub fn default_view_camera_target() -> [f64; 3] {
    [0.0, 0.0, 0.0]
}

pub fn default_view_camera_fov() -> f64 {
    45.0
}

pub fn default_view_show_mode() -> String {
    "shaded".into()
}

/// 🌞️ Serialized default [`semio_plugin::WorldSunConfig`] — stored as raw JSON because
/// `WorldSunConfig` is a framework type without a `semio_framework_dsl_record_derive::DslRecord` impl.
pub fn default_view_sun_json() -> String {
    semio_framework_pack_json::to_json_string(&semio_plugin::WorldSunConfig::default())
}
//#endregion 🔖️ViewCamera

//#region 🔖️Config
/// ⚙️ `Generation3dViewer`'s real `ArtifactViewer::Config` — persisted local view state that
/// round-trips through the config `ArtifactStore` with a true `inverse` per leaf.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_os_kernel::DslArtifact, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase", default)]
#[artifact(extension = "generation3dviewcfg")]
#[artifact(id = "procedural.generation3dviewcfg")]
#[dsl(layout = "lines")]
pub struct Generation3dViewConfig {
    /// 🌀️ Level-of-detail tessellation deflection (`""`/`coarse`/`fine`).
    pub lod_mode: String,
    /// 👁️ Preview shading mode (`shaded`/`shaded+edges`/`wireframe`/`points`).
    pub show_mode: String,
    /// 🎥️ The 3D preview viewport camera.
    #[dsl(block)]
    pub preview_camera: Generation3dViewCamera,
    /// 🔐️ JSON-encoded `semio_plugin::WorldSunConfig`.
    #[value(default = "default_view_sun_json")]
    pub sun_json: String,
    /// 🎨️ What this surface is looking at, in the picker's own three states: `None` — nothing has
    /// been picked, so the document this session OPENED; `Some("")` — the picker's `No example` row,
    /// which shows NO example; `Some(id)` — that bundled example.
    ///
    /// 📚️ A read-only surface cannot rewrite its document, so picking an example is a CONFIG edit
    /// here, not a document mutation: `viewed_document` resolves this id to the example's projection
    /// and every read path (preview render, `flowEvalTick`, `pending_effects`, the interaction
    /// topology) goes through it (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
    ///
    /// 🕳️ `Some("")` is why this is an `Option` and not a bare `String`. A bare empty id had to mean
    /// both "never picked" and "picked `No example`", so the row resolved to the opened document —
    /// which in the playground IS a bundled example (the hexagonal mushroom column), so a row
    /// labelled `No example` silently showed one. Measured on the served viewer 2026-09-13: picking
    /// `No example` over `box-fillet-preview` published three meshes, `meshesLen 3641`, the column's
    /// own numbers. The sibling surface's own row was fixed the same way and CLEARS
    /// (`✏️editor/🎮️commands/🎨️set`); a label that promises no example must not load
    /// one on either surface.
    pub active_example_id: Option<String>,
}

impl Default for Generation3dViewConfig {
    fn default() -> Self {
        Self { lod_mode: String::new(), show_mode: default_view_show_mode(), preview_camera: Generation3dViewCamera::default(), sun_json: default_view_sun_json(), active_example_id: None }
    }
}

impl Generation3dViewConfig {
    /// 🔍️ Parses `sun_json` — falls back to `WorldSunConfig::default()` on any malformed value.
    pub fn sun(&self) -> semio_plugin::WorldSunConfig {
        semio_framework_pack_json::from_json_str(&self.sun_json, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap_or_default()
    }

    /// 🧊️ Tessellation deflection for the current LOD — coarser LOD means fewer triangles per
    /// evaluated handle, the viewer's only payload-size lever.
    pub fn tolerance(&self) -> f64 {
        match self.lod_mode.as_str() {
            "coarse" => 0.15,
            "fine" => 0.02,
            _ => 0.05,
        }
    }

    /// 🫙️ The effective shading mode, with the empty (never-set) value resolved to `shaded`.
    pub fn effective_show_mode(&self) -> &str {
        if self.show_mode.is_empty() {
            "shaded"
        } else {
            self.show_mode.as_str()
        }
    }
}

//#region 🔖️ArtifactCodec
/// 📜️ Handcrafted ArtifactDsl: uses this type's `__dsl_*` helpers + parse/print, not derive emission.
impl pack::snapshot::ArtifactDsl for Generation3dViewConfig {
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

/// 📦️ Handcrafted ArtifactPack: envelope-wrapped pack body via `__dsl_*` record lowering.
impl pack::snapshot::ArtifactPack for Generation3dViewConfig {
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
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for Generation3dViewConfig {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}
//#endregion 🔖️ArtifactCodec

impl store::ConfigRecord for Generation3dViewConfig {}
//#endregion 🔖️Config

#[path = "🧬️schema/🧬️mutations/🦀️.rs"]
mod mutations;
pub use mutations::*;

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

#[path = "🚪️io/🦀️.rs"]
pub mod io;

/// 🩹 Owned-field diff of [`Generation3dViewConfig`]: exactly the fields a leaf sets.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue)]
#[value(rename_all = "camelCase", default)]
pub struct Generation3dViewConfigPatch {
    pub lod_mode: Option<String>,
    pub show_mode: Option<String>,
    pub preview_camera: Option<Generation3dViewCamera>,
    pub sun_json: Option<String>,
    pub active_example_id: Option<Generation3dActiveExampleChange>,
}

/// 🔺️ One change of the nullable `active_example_id`: the inner `None` clears it.
#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct Generation3dActiveExampleChange {
    pub id: Option<String>,
}

impl protocol::MutationDiff<Generation3dViewConfig> for Generation3dViewConfigPatch {}

impl protocol::ColdMutationDiff<Generation3dViewConfig> for Generation3dViewConfigPatch {
    fn absorb(&mut self, other: Self) {
        self.lod_mode = other.lod_mode.or_else(|| self.lod_mode.take());
        self.show_mode = other.show_mode.or_else(|| self.show_mode.take());
        self.preview_camera = other.preview_camera.or_else(|| self.preview_camera.take());
        self.sun_json = other.sun_json.or_else(|| self.sun_json.take());
        self.active_example_id = other.active_example_id.or_else(|| self.active_example_id.take());
    }

    fn apply(&self, unpublished: &mut Generation3dViewConfig, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let base = &*unpublished;
        *unpublished = Generation3dViewConfig {
            lod_mode: self.lod_mode.clone().unwrap_or_else(|| base.lod_mode.clone()),
            show_mode: self.show_mode.clone().unwrap_or_else(|| base.show_mode.clone()),
            preview_camera: self.preview_camera.clone().unwrap_or_else(|| base.preview_camera.clone()),
            sun_json: self.sun_json.clone().unwrap_or_else(|| base.sun_json.clone()),
            active_example_id: self.active_example_id.clone().map_or_else(|| base.active_example_id.clone(), |change| change.id),
            ..base.clone()
        };
        Ok(())
    }
}

impl protocol::DiffAlgebra<Generation3dViewConfig> for Generation3dViewConfigPatch {
    fn is_empty(&self) -> bool {
        self.lod_mode.is_none() && self.show_mode.is_none() && self.preview_camera.is_none() && self.sun_json.is_none() && self.active_example_id.is_none()
    }
}

impl protocol::ColdDiffAlgebra<Generation3dViewConfig> for Generation3dViewConfigPatch {
    fn inverse(&self, base: &Generation3dViewConfig) -> Self {
        Self {
            lod_mode: self.lod_mode.as_ref().map(|_| base.lod_mode.clone()),
            show_mode: self.show_mode.as_ref().map(|_| base.show_mode.clone()),
            preview_camera: self.preview_camera.as_ref().map(|_| base.preview_camera.clone()),
            sun_json: self.sun_json.as_ref().map(|_| base.sun_json.clone()),
            active_example_id: self.active_example_id.as_ref().map(|_| Generation3dActiveExampleChange { id: base.active_example_id.clone() }),
        }
    }
}

#[path = "🧬️schema/🦀️.rs"]
pub mod schema;
