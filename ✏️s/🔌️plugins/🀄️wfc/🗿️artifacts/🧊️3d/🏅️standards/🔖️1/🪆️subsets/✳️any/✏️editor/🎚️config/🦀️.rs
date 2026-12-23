//! 🧮️ WFC 3D editor — PER-WINDOW-INSTANCE view state (`Wfc3dConfig`) and its operation enum.
//!
//! This is APP state, not document state: nothing in it survives into the `.wfc3d` document. One
//! instance exists per pane, so the `wfc-graph` window and the `wfc-3d-preview` window each keep
//! their own camera, and the armed tile the graph window pins with is a per-pane choice too. It
//! round-trips through its own `ArtifactStore` exactly like document content, with a real inverse per
//! `Wfc3dConfigMutation` rather than never being VCS'd at all.

use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️Config
/// 🧮️ `Wfc3dEditor::Config` — the camera this pane looks through, plus the tile `pin-slot` arms.
/// `camera_*` are the 2d graph pane's pan/zoom; `orbit_*` are the 3d preview pane's orbit pose, kept
/// as plain scalars so one config type serves both panes without a variant per surface kind.
#[derive(semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, Clone, Debug, PartialEq, ToValue, FromValue, semio_os_kernel::DslArtifact, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase", default)]
#[cfg_attr(test, serde(rename_all = "camelCase", default))]
#[artifact(extension = "wfc3dcfg")]
#[artifact(id = "wfc.wfc3d.config")]
#[dsl(layout = "lines")]
pub struct Wfc3dConfig {
    /// 🎥️ Viewport camera x for THIS pane.
    pub camera_x: f64,
    /// 🎥️ Viewport camera y for THIS pane.
    pub camera_y: f64,
    /// 🎥️ Viewport zoom for THIS pane.
    pub camera_zoom: f64,
    /// 🀄️ The tile a pin gesture in THIS pane assigns; empty means "the document's first tile".
    pub active_tile_id: String,
    /// 🎯️ The x of the point the 3d preview orbits.
    pub orbit_target_x: f64,
    /// 🎯️ The y of the point the 3d preview orbits.
    pub orbit_target_y: f64,
    /// 🎯️ The z of the point the 3d preview orbits.
    pub orbit_target_z: f64,
    /// 🧭️ The heading of the 3d preview camera in radians about +z.
    pub orbit_yaw: f64,
    /// 📐️ The elevation of the 3d preview camera in radians above the xy plane.
    pub orbit_pitch: f64,
    /// 📏️ The distance from the orbit target; `0` means the pane has no authored pose and frames the document.
    pub orbit_distance: f64,
    /// 👓️ What the 3d preview shows around the selection: `all`, `ghost` or `isolate`.
    pub view_mode: String,
    /// 🕸️ How many edges the neighbourhood of the selection reaches while ghosting or isolating.
    pub neighbour_depth: u32,
}

//#region 🔖️ArtifactCodec
/// 📜️ Handcrafted `ArtifactDsl`: uses this type's `__dsl_*` helpers, not derive emission.
impl pack::snapshot::ArtifactDsl for Wfc3dConfig {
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

/// 📦️ Handcrafted `ArtifactPack`: envelope-wrapped pack body via `__dsl_*` record lowering.
impl pack::snapshot::ArtifactPack for Wfc3dConfig {
    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        let inner = store::pack_rt::encode_document(&Self::__dsl_spec(), &self.__dsl_to_record(), options)?;
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1).map_err(|error| store::PackError::from(error.into_value_error()))?;
        Ok(store::semio_format::wrap_binary(&envelope, &inner))
    }
    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, inner) = store::semio_format::unwrap_binary(bytes).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _report) = store::pack_rt::decode_document(&inner, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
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
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for Wfc3dConfig {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}
//#endregion 🔖️ArtifactCodec

impl Default for Wfc3dConfig {
    fn default() -> Self {
        Self { camera_x: 0.0, camera_y: 0.0, camera_zoom: 1.0, active_tile_id: String::new(), orbit_target_x: 0.0, orbit_target_y: 0.0, orbit_target_z: 0.0, orbit_yaw: 0.0, orbit_pitch: 0.0, orbit_distance: 0.0, view_mode: "all".into(), neighbour_depth: 1 }
    }
}

impl store::ConfigRecord for Wfc3dConfig {}

/// 🔺️ Field-sparse diff of [`Wfc3dConfig`]: each field is an optional absolute value.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct Wfc3dConfigDiff {
    pub camera_x: Option<f64>,
    pub camera_y: Option<f64>,
    pub camera_zoom: Option<f64>,
    pub active_tile_id: Option<String>,
    pub orbit_target_x: Option<f64>,
    pub orbit_target_y: Option<f64>,
    pub orbit_target_z: Option<f64>,
    pub orbit_yaw: Option<f64>,
    pub orbit_pitch: Option<f64>,
    pub orbit_distance: Option<f64>,
    pub view_mode: Option<String>,
    pub neighbour_depth: Option<u32>,
}

impl protocol::DiffAlgebra<Wfc3dConfig> for Wfc3dConfigDiff {
    fn is_empty(&self) -> bool {
        self.camera_x.is_none() && self.camera_y.is_none() && self.camera_zoom.is_none() && self.active_tile_id.is_none() && self.orbit_target_x.is_none() && self.orbit_target_y.is_none() && self.orbit_target_z.is_none() && self.orbit_yaw.is_none() && self.orbit_pitch.is_none() && self.orbit_distance.is_none() && self.view_mode.is_none() && self.neighbour_depth.is_none()
    }
}

impl protocol::ColdDiffAlgebra<Wfc3dConfig> for Wfc3dConfigDiff {
    fn inverse(&self, base: &Wfc3dConfig) -> Self {
        Self {
            camera_x: self.camera_x.as_ref().map(|_| base.camera_x.clone()),
            camera_y: self.camera_y.as_ref().map(|_| base.camera_y.clone()),
            camera_zoom: self.camera_zoom.as_ref().map(|_| base.camera_zoom.clone()),
            active_tile_id: self.active_tile_id.as_ref().map(|_| base.active_tile_id.clone()),
            orbit_target_x: self.orbit_target_x.map(|_| base.orbit_target_x),
            orbit_target_y: self.orbit_target_y.map(|_| base.orbit_target_y),
            orbit_target_z: self.orbit_target_z.map(|_| base.orbit_target_z),
            orbit_yaw: self.orbit_yaw.map(|_| base.orbit_yaw),
            orbit_pitch: self.orbit_pitch.map(|_| base.orbit_pitch),
            orbit_distance: self.orbit_distance.map(|_| base.orbit_distance),
            view_mode: self.view_mode.as_ref().map(|_| base.view_mode.clone()),
            neighbour_depth: self.neighbour_depth.map(|_| base.neighbour_depth),
        }
    }
}

impl protocol::MutationDiff<Wfc3dConfig> for Wfc3dConfigDiff {}

impl protocol::ColdMutationDiff<Wfc3dConfig> for Wfc3dConfigDiff {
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
        if later.active_tile_id.is_some() {
            self.active_tile_id = later.active_tile_id;
        }
        macro_rules! absorb_scalar {
            ($($field:ident),*) => { $(if later.$field.is_some() { self.$field = later.$field; })* };
        }
        absorb_scalar!(orbit_target_x, orbit_target_y, orbit_target_z, orbit_yaw, orbit_pitch, orbit_distance, view_mode, neighbour_depth);
    }

    fn apply(&self, unpublished: &mut Wfc3dConfig, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        if let Some(value) = self.camera_x {
            unpublished.camera_x = value;
        }
        if let Some(value) = self.camera_y {
            unpublished.camera_y = value;
        }
        if let Some(value) = self.camera_zoom {
            unpublished.camera_zoom = value;
        }
        if let Some(value) = &self.active_tile_id {
            unpublished.active_tile_id.clone_from(value);
        }
        macro_rules! apply_scalar {
            ($($field:ident),*) => { $(if let Some(value) = self.$field { unpublished.$field = value; })* };
        }
        if let Some(value) = &self.view_mode {
            unpublished.view_mode.clone_from(value);
        }
        apply_scalar!(orbit_target_x, orbit_target_y, orbit_target_z, orbit_yaw, orbit_pitch, orbit_distance, neighbour_depth);
        Ok(())
    }
}

/// 🀄️ The tile a pin gesture in this pane assigns: the armed id when it names a real tile, else the
/// document's first tile — never an empty id that `pin-slot` would refuse.
pub fn wfc3d_active_tile_id(config: &Wfc3dConfig, document: &crate::Wfc3dSnapshot) -> Option<String> {
    if !config.active_tile_id.is_empty() && document.tiles.iter().any(|tile| tile.id == config.active_tile_id) {
        return Some(config.active_tile_id.clone());
    }
    document.tiles.first().map(|tile| tile.id.clone())
}
//#endregion 🔖️Config

#[path = "🧬️schema/🧬️mutations/🦀️.rs"]
pub mod mutations;
pub use mutations::*;

//#region 🧪️Tests

//#endregion 🧪️Tests



#[path = "🚪️io/🦀️.rs"]
pub mod io;
