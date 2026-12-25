//! 🪟️ Exact-instance persisted and ephemeral ownership for the two 2D-grid panes.
//!
//! Each pane owns its camera and grid controls; solve results belong to app transient state.

use crate::editor::grid2d::modes::edit::windows::{grid, preview};

/// 🎚️ ONE exact pane's persisted-local options. `WindowConfigOwner::State` requires
/// `dsl::DslField`, which `#[derive(dsl::DslArtifact)]` emits alongside the `__dsl_*` helpers the
/// record-backed `ArtifactDsl`/`ArtifactPack` below are written against.
#[derive(semio_framework_dsl_record_derive::DslRecord, Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_os_kernel::DslArtifact, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase")]
#[dsl(layout = "lines")]
#[artifact(id = "s.wfc.grid2d.windowconfig", extension = "wfcgrid2dwindowcfg")]
pub struct Grid2dWindowConfig {
    pub camera_x: f64,
    pub camera_y: f64,
    pub camera_zoom: f64,
    pub grid_visible: bool,
    pub grid_snap_enabled: bool,
    pub grid_factor: f64,
    /// 🀄️ The tile id the `pin` utility writes into a clicked cell. Empty means "the first tile".
    pub active_tile_id: String,
    /// 🎯️ The cells the pane's next fill run collapses, as [`crate::editor::grid2d::cells::encode_scope`] text. Empty collapses the whole grid.
    pub run_scope: String,
}

impl Default for Grid2dWindowConfig {
    fn default() -> Self {
        Self { camera_x: 0.0, camera_y: 0.0, camera_zoom: 1.0, grid_visible: true, grid_snap_enabled: true, grid_factor: 1.0, active_tile_id: String::new(), run_scope: String::new() }
    }
}

/// 🎥️ The camera a pane actually draws and hit-tests with. An untouched camera sits at the world
/// ORIGIN, which parks the whole grid in the viewport's lower-right quadrant — the same
/// "an unset cursor must fall back to a real entry" law the active tile obeys — so a pane whose
/// camera has never been written centres on the authored grid instead. Both the renderer and
/// `grid::cell_at` read this, so a click and the pixel under it can never disagree.
pub fn effective_camera(document: &crate::schema::snapshot::Grid2dSnapshot, config: &Grid2dWindowConfig) -> (f64, f64, f64) {
    let zoom = if config.camera_zoom > 0.0 { config.camera_zoom } else { 1.0 };
    if config.camera_x == 0.0 && config.camera_y == 0.0 {
        return (f64::from(document.width) * document.cell_width * 0.5, f64::from(document.height) * document.cell_height * 0.5, zoom);
    }
    (config.camera_x, config.camera_y, zoom)
}

/// 🫧️ Per-pane scratch that must never reach the document: the hovered cell under the pointer.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct Grid2dWindowTransient {
    pub hovered_cell: String,
}

/// 🔺️ Field-sparse diff of [`Grid2dWindowConfig`]: each field is an optional absolute value.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct Grid2dWindowConfigDiff {
    pub camera_x: Option<f64>,
    pub camera_y: Option<f64>,
    pub camera_zoom: Option<f64>,
    pub grid_visible: Option<bool>,
    pub grid_snap_enabled: Option<bool>,
    pub grid_factor: Option<f64>,
    pub active_tile_id: Option<String>,
    pub run_scope: Option<String>,
}

impl protocol::DiffAlgebra<Grid2dWindowConfig> for Grid2dWindowConfigDiff {
    fn is_empty(&self) -> bool {
        self.camera_x.is_none() && self.camera_y.is_none() && self.camera_zoom.is_none() && self.grid_visible.is_none() && self.grid_snap_enabled.is_none() && self.grid_factor.is_none() && self.active_tile_id.is_none() && self.run_scope.is_none()
    }
}

impl protocol::ColdDiffAlgebra<Grid2dWindowConfig> for Grid2dWindowConfigDiff {
    fn inverse(&self, base: &Grid2dWindowConfig) -> Self {
        Self {
            camera_x: self.camera_x.as_ref().map(|_| base.camera_x.clone()),
            camera_y: self.camera_y.as_ref().map(|_| base.camera_y.clone()),
            camera_zoom: self.camera_zoom.as_ref().map(|_| base.camera_zoom.clone()),
            grid_visible: self.grid_visible.as_ref().map(|_| base.grid_visible.clone()),
            grid_snap_enabled: self.grid_snap_enabled.as_ref().map(|_| base.grid_snap_enabled.clone()),
            grid_factor: self.grid_factor.as_ref().map(|_| base.grid_factor.clone()),
            active_tile_id: self.active_tile_id.as_ref().map(|_| base.active_tile_id.clone()),
            run_scope: self.run_scope.as_ref().map(|_| base.run_scope.clone()),
        }
    }
}

impl protocol::MutationDiff<Grid2dWindowConfig> for Grid2dWindowConfigDiff {}

impl protocol::ColdMutationDiff<Grid2dWindowConfig> for Grid2dWindowConfigDiff {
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
        if later.grid_visible.is_some() {
            self.grid_visible = later.grid_visible;
        }
        if later.grid_snap_enabled.is_some() {
            self.grid_snap_enabled = later.grid_snap_enabled;
        }
        if later.grid_factor.is_some() {
            self.grid_factor = later.grid_factor;
        }
        if later.active_tile_id.is_some() {
            self.active_tile_id = later.active_tile_id;
        }
        if later.run_scope.is_some() {
            self.run_scope = later.run_scope;
        }
    }

    fn apply(&self, unpublished: &mut Grid2dWindowConfig, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let base = &*unpublished;
        let mut next = base.clone();
        if let Some(value) = &self.camera_x {
            next.camera_x.clone_from(value);
        }
        if let Some(value) = &self.camera_y {
            next.camera_y.clone_from(value);
        }
        if let Some(value) = &self.camera_zoom {
            next.camera_zoom.clone_from(value);
        }
        if let Some(value) = &self.grid_visible {
            next.grid_visible.clone_from(value);
        }
        if let Some(value) = &self.grid_snap_enabled {
            next.grid_snap_enabled.clone_from(value);
        }
        if let Some(value) = &self.grid_factor {
            next.grid_factor.clone_from(value);
        }
        if let Some(value) = &self.active_tile_id {
            next.active_tile_id.clone_from(value);
        }
        if let Some(value) = &self.run_scope {
            next.run_scope.clone_from(value);
        }
        *unpublished = next;
        Ok(())
    }
}

/// 🧩️ Payload of [`Grid2dWindowConfigMutation::SetActiveTile`]: the absolute value of exactly its fields.
#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct Grid2dWindowConfigSetActiveTile {
    pub tile_id: String,
}

/// 🧩️ Payload of [`Grid2dWindowConfigMutation::SetCamera`]: the absolute value of exactly its fields.
#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct Grid2dWindowConfigSetCamera {
    pub x: f64,
    pub y: f64,
    pub zoom: f64,
}

/// 🧩️ Payload of [`Grid2dWindowConfigMutation::SetGridVisible`]: the absolute value of exactly its fields.
#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct Grid2dWindowConfigSetGridVisible {
    pub visible: bool,
}

/// 🧩️ Payload of [`Grid2dWindowConfigMutation::SetGridSnapEnabled`]: the absolute value of exactly its fields.
#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct Grid2dWindowConfigSetGridSnapEnabled {
    pub enabled: bool,
}

/// 🧩️ Payload of [`Grid2dWindowConfigMutation::SetGridFactor`]: the absolute value of exactly its fields.
#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct Grid2dWindowConfigSetGridFactor {
    pub factor: f64,
}

/// 🧩️ Payload of [`Grid2dWindowConfigMutation::SetRunScope`]: the absolute value of exactly its fields.
#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct Grid2dWindowConfigSetRunScope {
    pub scope: String,
}

/// 🪟️ The 2D grid window configuration's mutation vocabulary: one absolute setter per field group.
#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum Grid2dWindowConfigMutation {
    SetActiveTile(Grid2dWindowConfigSetActiveTile),
    SetCamera(Grid2dWindowConfigSetCamera),
    SetGridVisible(Grid2dWindowConfigSetGridVisible),
    SetGridSnapEnabled(Grid2dWindowConfigSetGridSnapEnabled),
    SetGridFactor(Grid2dWindowConfigSetGridFactor),
    SetRunScope(Grid2dWindowConfigSetRunScope),
}
semio_os_kernel::original_pack_value_operation_receiving!(Grid2dWindowConfigMutation);

impl semio_plugin::WindowConfigApplyMutation<Grid2dWindowConfig> for Grid2dWindowConfigMutation {
    fn exchange(self, post: &mut Grid2dWindowConfig) -> Result<Self, (semio_framework_value::ValueError, Self)> {
        Ok(match self {
            Self::SetActiveTile(Grid2dWindowConfigSetActiveTile { mut tile_id }) => {
                std::mem::swap(&mut tile_id, &mut post.active_tile_id);
                Self::SetActiveTile(Grid2dWindowConfigSetActiveTile { tile_id })
            }
            Self::SetCamera(Grid2dWindowConfigSetCamera { mut x, mut y, mut zoom }) => {
                std::mem::swap(&mut x, &mut post.camera_x);
                std::mem::swap(&mut y, &mut post.camera_y);
                std::mem::swap(&mut zoom, &mut post.camera_zoom);
                Self::SetCamera(Grid2dWindowConfigSetCamera { x, y, zoom })
            }
            Self::SetGridVisible(Grid2dWindowConfigSetGridVisible { mut visible }) => {
                std::mem::swap(&mut visible, &mut post.grid_visible);
                Self::SetGridVisible(Grid2dWindowConfigSetGridVisible { visible })
            }
            Self::SetGridSnapEnabled(Grid2dWindowConfigSetGridSnapEnabled { mut enabled }) => {
                std::mem::swap(&mut enabled, &mut post.grid_snap_enabled);
                Self::SetGridSnapEnabled(Grid2dWindowConfigSetGridSnapEnabled { enabled })
            }
            Self::SetGridFactor(Grid2dWindowConfigSetGridFactor { mut factor }) => {
                std::mem::swap(&mut factor, &mut post.grid_factor);
                Self::SetGridFactor(Grid2dWindowConfigSetGridFactor { factor })
            }
            Self::SetRunScope(Grid2dWindowConfigSetRunScope { mut scope }) => {
                std::mem::swap(&mut scope, &mut post.run_scope);
                Self::SetRunScope(Grid2dWindowConfigSetRunScope { scope })
            }
        })
    }
    fn payload_bytes(&self) -> usize {
        match self {
            Self::SetActiveTile(Grid2dWindowConfigSetActiveTile { tile_id }) => tile_id.len(),
            Self::SetRunScope(Grid2dWindowConfigSetRunScope { scope }) => scope.len(),
            _ => 0,
        }
    }
}

impl protocol::Mutation<Grid2dWindowConfig> for Grid2dWindowConfigMutation {
    type Diff = Grid2dWindowConfigDiff;
    const DESCRIPTORS: &'static [protocol::MutationLeafDescriptor] = &[
        protocol::MutationLeafDescriptor {
            schema_version: 1,
            owner: "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🪟️window",
            semantic_kind: "set-active-tile",
            display_name: "Set Active Tile",
            emoji: "🪟️",
            aggregate_variant: "SetActiveTile",
            payload_schema: "wfc.grid2dwindowconfig",
            text_opcode: None,
            binary_tag: None,
            invertibility: protocol::MutationInvertibility::ExplicitMutation,
            diff_participation: protocol::MutationDiffParticipation::Detect,
            outcome_classes: &[protocol::MutationOutcomeClass::Applied],
            composition: protocol::MutationComposition::Atomic,
            required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],
        },
        protocol::MutationLeafDescriptor {
            schema_version: 1,
            owner: "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🪟️window",
            semantic_kind: "set-camera",
            display_name: "Set Camera",
            emoji: "🪟️",
            aggregate_variant: "SetCamera",
            payload_schema: "wfc.grid2dwindowconfig",
            text_opcode: None,
            binary_tag: None,
            invertibility: protocol::MutationInvertibility::ExplicitMutation,
            diff_participation: protocol::MutationDiffParticipation::Detect,
            outcome_classes: &[protocol::MutationOutcomeClass::Applied],
            composition: protocol::MutationComposition::Atomic,
            required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],
        },
        protocol::MutationLeafDescriptor {
            schema_version: 1,
            owner: "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🪟️window",
            semantic_kind: "set-grid-visible",
            display_name: "Set Grid Visible",
            emoji: "🪟️",
            aggregate_variant: "SetGridVisible",
            payload_schema: "wfc.grid2dwindowconfig",
            text_opcode: None,
            binary_tag: None,
            invertibility: protocol::MutationInvertibility::ExplicitMutation,
            diff_participation: protocol::MutationDiffParticipation::Detect,
            outcome_classes: &[protocol::MutationOutcomeClass::Applied],
            composition: protocol::MutationComposition::Atomic,
            required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],
        },
        protocol::MutationLeafDescriptor {
            schema_version: 1,
            owner: "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🪟️window",
            semantic_kind: "set-grid-snap-enabled",
            display_name: "Set Grid Snap Enabled",
            emoji: "🪟️",
            aggregate_variant: "SetGridSnapEnabled",
            payload_schema: "wfc.grid2dwindowconfig",
            text_opcode: None,
            binary_tag: None,
            invertibility: protocol::MutationInvertibility::ExplicitMutation,
            diff_participation: protocol::MutationDiffParticipation::Detect,
            outcome_classes: &[protocol::MutationOutcomeClass::Applied],
            composition: protocol::MutationComposition::Atomic,
            required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],
        },
        protocol::MutationLeafDescriptor {
            schema_version: 1,
            owner: "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🪟️window",
            semantic_kind: "set-grid-factor",
            display_name: "Set Grid Factor",
            emoji: "🪟️",
            aggregate_variant: "SetGridFactor",
            payload_schema: "wfc.grid2dwindowconfig",
            text_opcode: None,
            binary_tag: None,
            invertibility: protocol::MutationInvertibility::ExplicitMutation,
            diff_participation: protocol::MutationDiffParticipation::Detect,
            outcome_classes: &[protocol::MutationOutcomeClass::Applied],
            composition: protocol::MutationComposition::Atomic,
            required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],
        },
        protocol::MutationLeafDescriptor {
            schema_version: 1,
            owner: "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🪟️window",
            semantic_kind: "set-run-scope",
            display_name: "Set Run Scope",
            emoji: "🪟️",
            aggregate_variant: "SetRunScope",
            payload_schema: "wfc.grid2dwindowconfig",
            text_opcode: None,
            binary_tag: None,
            invertibility: protocol::MutationInvertibility::ExplicitMutation,
            diff_participation: protocol::MutationDiffParticipation::Detect,
            outcome_classes: &[protocol::MutationOutcomeClass::Applied],
            composition: protocol::MutationComposition::Atomic,
            required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],
        },
    ];
    fn descriptor(&self) -> &'static protocol::MutationLeafDescriptor {
        match self {
            Self::SetActiveTile(_) => &Self::DESCRIPTORS[0],
            Self::SetCamera(_) => &Self::DESCRIPTORS[1],
            Self::SetGridVisible(_) => &Self::DESCRIPTORS[2],
            Self::SetGridSnapEnabled(_) => &Self::DESCRIPTORS[3],
            Self::SetGridFactor(_) => &Self::DESCRIPTORS[4],
            Self::SetRunScope(_) => &Self::DESCRIPTORS[5],
        }
    }
}

impl protocol::ColdMutation<Grid2dWindowConfig> for Grid2dWindowConfigMutation {
    type ReferenceDiff = Grid2dWindowConfigDiff;
    fn diff(&self, base: &Grid2dWindowConfig) -> protocol::MutationOutcome<Grid2dWindowConfigDiff> {
        let diff = match self {
            Self::SetActiveTile(Grid2dWindowConfigSetActiveTile { tile_id }) => Grid2dWindowConfigDiff { active_tile_id: (base.active_tile_id != *tile_id).then(|| tile_id.clone()), ..Default::default() },
            Self::SetCamera(Grid2dWindowConfigSetCamera { x, y, zoom }) => Grid2dWindowConfigDiff { camera_x: (base.camera_x != *x).then(|| x.clone()), camera_y: (base.camera_y != *y).then(|| y.clone()), camera_zoom: (base.camera_zoom != *zoom).then(|| zoom.clone()), ..Default::default() },
            Self::SetGridVisible(Grid2dWindowConfigSetGridVisible { visible }) => Grid2dWindowConfigDiff { grid_visible: (base.grid_visible != *visible).then(|| visible.clone()), ..Default::default() },
            Self::SetGridSnapEnabled(Grid2dWindowConfigSetGridSnapEnabled { enabled }) => Grid2dWindowConfigDiff { grid_snap_enabled: (base.grid_snap_enabled != *enabled).then(|| enabled.clone()), ..Default::default() },
            Self::SetGridFactor(Grid2dWindowConfigSetGridFactor { factor }) => Grid2dWindowConfigDiff { grid_factor: (base.grid_factor != *factor).then(|| factor.clone()), ..Default::default() },
            Self::SetRunScope(Grid2dWindowConfigSetRunScope { scope }) => Grid2dWindowConfigDiff { run_scope: (base.run_scope != *scope).then(|| scope.clone()), ..Default::default() },
        };
        if protocol::DiffAlgebra::<Grid2dWindowConfig>::is_empty(&diff) {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", "The window configuration already holds that value.");
        }
        protocol::MutationOutcome::new(diff)
    }
    fn inverse(&self, base: &Grid2dWindowConfig) -> Result<Vec<Self>, semio_framework_value::ValueError> {
        Ok(vec![match self {
            Self::SetActiveTile(_) => Self::SetActiveTile(Grid2dWindowConfigSetActiveTile { tile_id: base.active_tile_id.clone() }),
            Self::SetCamera(_) => Self::SetCamera(Grid2dWindowConfigSetCamera { x: base.camera_x.clone(), y: base.camera_y.clone(), zoom: base.camera_zoom.clone() }),
            Self::SetGridVisible(_) => Self::SetGridVisible(Grid2dWindowConfigSetGridVisible { visible: base.grid_visible.clone() }),
            Self::SetGridSnapEnabled(_) => Self::SetGridSnapEnabled(Grid2dWindowConfigSetGridSnapEnabled { enabled: base.grid_snap_enabled.clone() }),
            Self::SetGridFactor(_) => Self::SetGridFactor(Grid2dWindowConfigSetGridFactor { factor: base.grid_factor.clone() }),
            Self::SetRunScope(_) => Self::SetRunScope(Grid2dWindowConfigSetRunScope { scope: base.run_scope.clone() }),
        }])
    }
}
/// 📜️ Record-backed text form — the derived `__dsl_spec` grammar inside this window kind's semio
/// text envelope.
impl pack::snapshot::ArtifactDsl for Grid2dWindowConfig {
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
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Dsl, 1).expect("valid 2D grid window envelope");
        store::semio_format::wrap_text(&envelope, &body)
    }
}

/// 🎒️ Record-backed pack form. `record_spec` is what the retained window-config loader reads to
/// decode a mounted pack field-by-field; returning `None` would fail every retained load of these
/// window kinds with `WindowConfigPackLoadDiagnostic::TypedState`.
impl pack::snapshot::ArtifactPack for Grid2dWindowConfig {
    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        let body = store::pack_rt::encode_document(&Self::__dsl_spec(), &self.__dsl_to_record(), options)?;
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1).map_err(|error| store::PackError::from(error.into_value_error()))?;
        Ok(store::semio_format::wrap_binary(&envelope, &body))
    }
    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, body) = store::semio_format::unwrap_binary(bytes).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _) = store::pack_rt::decode_document(&body, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, body) = store::semio_format::unwrap_binary_source(source).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _) = store::pack_rt::decode_document_from_source(&body, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> {
        Some(Self::__dsl_spec())
    }
}
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for Grid2dWindowConfig {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}

impl store::ConfigRecord for Grid2dWindowConfig {}

macro_rules! mutation_wire {
    ($mutation:ty) => {
        impl protocol::OpText for $mutation {
            fn print_op(&self) -> String {
                semio_framework_pack_json::to_json_string(self)
            }
            fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
                semio_framework_pack_json::from_json_str(line, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| semio_framework_diagnostic::TextError::from_value_error(error, semio_framework_diagnostic::TextSpan::at(1, 1)))
            }
        }
        impl protocol::OpBinary for $mutation {
            fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
                Ok(protocol::OpText::print_op(self).into_bytes())
            }
            fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
                let text = std::str::from_utf8(bytes).map_err(|error| protocol::ProtocolError::Pack(store::PackError::from(semio_framework_value::ValueError::from(error))))?;
                semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| protocol::ProtocolError::Pack(store::PackError::from(error)))
            }
        }
    };
}

mutation_wire!(Grid2dWindowConfigMutation);


macro_rules! owners {
    ($config:ident, $transient:ident, $kind:expr) => {
        pub struct $config;
        impl semio_plugin::WindowConfigOwner for $config {
    fn initial_state_demands()->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{Ok(semio_framework_value::RetirementDemand{copy_bytes:2*std::mem::size_of::<Self::State>(),depth:1,..Default::default()})}
    fn initial_state(grant:semio_framework_value::RetainedCloneGrant)->Result<(Self::State,semio_framework_value::RetainedCloneProgress),semio_framework_value::ValueError>{let d=Self::initial_state_demands()?;if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,d){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original window config birth is not funded"))}Ok((Self::State::default(),semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))}
    fn initial_state_pack_source(state:&Self::State)->Result<(&dyn semio_framework_dsl_record::native_encoding::FieldProjectionSource,semio_framework_dsl_record::BorrowedRecordSpec),semio_framework_value::ValueError>{Ok((state,<Self::State as semio_framework_dsl_record::BorrowedDslRecord>::RECORD))}
            const WINDOW_KIND_ID: &'static str = $kind;
            const SCHEMA: &'static str = "wfc.grid2dwindowconfig";
            const MAXIMUM_PUBLICATION_BYTES: usize = 65_536;
            type State = Grid2dWindowConfig;
            type Mutation = Grid2dWindowConfigMutation;
            type Edit = semio_plugin::WindowConfigApplyEdit<Grid2dWindowConfig, Grid2dWindowConfigMutation>;
            const MAXIMUM_PREPARATION_DEPTH: usize = 64;
            fn build_retained_edit() -> std::sync::Arc<Self::Edit> {
                std::sync::Arc::new(semio_plugin::WindowConfigApplyEdit::new())
            }
            fn preparation_source_birth() -> semio_framework_value::retained_clone::RetainedCloneBirthDemand { semio_plugin::bounded_window_config_preparation_source_birth::<Self>() }
            fn build_store_owners(grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::State, Self::Mutation>, semio_framework_value::retained_clone::RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::State, Self::Mutation>> { semio_plugin::bounded_window_config_store_owners::<Self>(grant) }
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
        pub struct $transient;
        impl semio_plugin::WindowTransientOwner for $transient {
            const WINDOW_KIND_ID: &'static str = $kind;
            type State = Grid2dWindowTransient;
            type Mutation = Grid2dWindowTransientMutation;
    fn owners_birth_demands()->semio_framework_value::RetirementDemand{semio_plugin::transfer_owners_birth_demands::<Self::State,Self::Mutation>()}
    fn build_owners() -> semio_plugin::WindowTransientOwnerBundle<Self::State, Self::Mutation> {
                let state = std::sync::Arc::new(semio_framework_value::OwnedValueRetirementFactory::<Self::State>::default());
                let mutation = std::sync::Arc::new(semio_framework_value::OwnedValueRetirementFactory::<Self::Mutation>::default());
                let preparation = std::sync::Arc::new(store::ArtifactEphemeralTransferPreparationFactory::new(Grid2dWindowTransientMutation::footprint, Grid2dWindowTransientMutation::into_state, state.clone(), mutation.clone()));
                semio_plugin::WindowTransientOwnerBundle::new(preparation, state, mutation)
            }
        }
    };
}

owners!(Grid2dGridWindowConfigOwner, Grid2dGridWindowTransientOwner, grid::WINDOW_KIND_ID);
owners!(Grid2dPreviewWindowConfigOwner, Grid2dPreviewWindowTransientOwner, preview::WINDOW_KIND_ID);

pub fn register_config(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), semio_plugin::Fault> {
    registry.register::<Grid2dGridWindowConfigOwner>()?;
    registry.register::<Grid2dPreviewWindowConfigOwner>()
}

pub fn register_transient(registry: &mut semio_plugin::WindowTransientOwnerRegistry) -> Result<(), semio_plugin::Fault> {
    registry.register::<Grid2dGridWindowTransientOwner>()?;
    registry.register::<Grid2dPreviewWindowTransientOwner>()
}

/// 🎚️ The config of the pane being rendered or dispatched — grid first, preview second, default
/// last, mirroring the per-window-instance lookup every sibling multi-pane editor uses.
pub fn config_from_view(view: &semio_plugin::ConfigView<'_, semio_plugin::NoConfig>) -> Grid2dWindowConfig {
    view.window::<Grid2dGridWindowConfigOwner>().or_else(|| view.window::<Grid2dPreviewWindowConfigOwner>()).cloned().unwrap_or_default()
}

pub fn config_from_snapshot(snapshot: Option<&semio_plugin::WindowConfigSnapshot>) -> Grid2dWindowConfig {
    snapshot.and_then(|snapshot| snapshot.get::<Grid2dGridWindowConfigOwner>().or_else(|| snapshot.get::<Grid2dPreviewWindowConfigOwner>())).cloned().unwrap_or_default()
}

pub fn transient_from_view(view: &semio_plugin::TransientView<'_, semio_plugin::NoTransient>) -> Grid2dWindowTransient {
    view.window::<Grid2dGridWindowTransientOwner>().or_else(|| view.window::<Grid2dPreviewWindowTransientOwner>()).cloned().unwrap_or_default()
}

fn window_kind(view: &semio_plugin::ViewModel) -> Option<(&str, &str)> {
    let id = view.window_id.as_deref()?;
    let kind = view.window_instances.iter().find(|window| window.id == id)?.window_kind_id.as_str();
    Some((id, kind))
}

/// 🪟️ Which pane kind is being rendered or dispatched right now.
pub fn kind_for_view(view: &semio_plugin::ViewModel) -> Option<&str> {
    window_kind(view).map(|(_, kind)| kind)
}

/// 🎯️ A run-window mutation addressed to the preview window `id`, from whichever window it was asked.
pub fn preview_config(id: &str, mutation: Grid2dWindowConfigMutation) -> semio_plugin::WindowConfigMutation {
    semio_plugin::WindowConfigMutation::of::<Grid2dPreviewWindowConfigOwner>(id, mutation)
}

/// 📮️ Addresses a config write at the EXACT window instance the command was dispatched in — a
/// config write that names the wrong pane silently lands in the other pane's store.
pub fn addressed_config(view: &semio_plugin::ViewModel, mutation: Grid2dWindowConfigMutation) -> Result<semio_plugin::WindowConfigMutation, semio_plugin::Fault> {
    let (id, kind) = window_kind(view).ok_or_else(|| semio_plugin::Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc.grid2d.window.required"), "wfc.grid2d.window.required"))?;
    match kind {
        grid::WINDOW_KIND_ID => Ok(semio_plugin::WindowConfigMutation::of::<Grid2dGridWindowConfigOwner>(id, mutation)),
        preview::WINDOW_KIND_ID => Ok(semio_plugin::WindowConfigMutation::of::<Grid2dPreviewWindowConfigOwner>(id, mutation)),
        _ => Err(semio_plugin::Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc.grid2d.window.kind-required"), "wfc.grid2d.window.kind-required")),
    }
}

semio_plugin::transient_root! {
    state: Grid2dWindowTransient,
    mutation: Grid2dWindowTransientMutation,
    diff: Grid2dWindowTransientDiff,
    owner: "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🪟️window",
    kind: "set-window-transient",
    display_name: "Set 2D Grid Window Transient",
    payload_schema: "wfc.grid2dwindowtransient",
    envelope: "s.wfc.grid2d.windowtransient",
    extension: "wfcgrid2dwindowtransient",
    fields: { hovered_cell: String },
}

semio_plugin::window_transient_transfer! {
    state: Grid2dWindowTransient,
    mutation: Grid2dWindowTransientMutation,
}


