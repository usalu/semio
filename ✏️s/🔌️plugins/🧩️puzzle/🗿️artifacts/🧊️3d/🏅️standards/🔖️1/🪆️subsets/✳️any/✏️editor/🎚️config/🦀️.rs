//! 🎛️ Puzzle 3D shared app preferences and the internal runtime assembled with one exact window.
//!
//! 🪟️ `Puzzle3dConfig` contains only shared fill, overlap, and distribution settings. Camera,
//! display, tool input, suggestion, and candidate state belong to `🪟️window`; fill progress and
//! checkpoints remain in the retained operation that owns their frozen input.

#![allow(clippy::result_large_err)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_os_kernel as vcs;
extern crate semio_framework_value_derive as value_derive;

use semio_plugin::WorldProjectionConfig;

use semio_plugin::WorldSunConfig;
use std::collections::HashMap;

//#region 🔖️Defaults
fn one_f64() -> f64 {
    1.0
}

fn default_true() -> bool {
    true
}

/// 🧲️ How deep (m) one object's surface may reach into another before a placement collides: 5 mm admits the numeric
/// contact of two docked faces and nothing a viewer would see as objects cutting into each other.
fn default_contact_tolerance() -> f64 {
    0.005
}

/// 🪣️ The fill count a fresh document asks for. Unbounded above — the planner plans toward exactly
/// this number and reports a document it cannot fill as a visible stall, never as a clamp
/// (ticket 26/09/13/INTERACTIVE-TOOLS-VISIBLE-PROCESS master plan §1 decisions 1 and 4). A hundred is
/// a run a person watches happen rather than a silent nothing at zero.
fn default_fill_count() -> u32 {
    100
}

fn default_manual_lod() -> f64 {
    100.0
}

fn default_grid_spacing() -> f64 {
    10.0
}

fn default_proximity_radius() -> f64 {
    0.75
}

fn default_chunk_size() -> f64 {
    256.0
}

fn default_voxel_dims() -> [u32; 3] {
    [1, 1, 1]
}

fn default_vortex_show() -> String {
    crate::PUZZLE3D_VORTEX_SHOW_SELECTED.into()
}

fn default_vortex_direction() -> String {
    crate::PUZZLE3D_VORTEX_DIRECTION_OUTWARDS.into()
}

fn default_selection_method() -> String {
    crate::PUZZLE3D_SELECTION_METHOD_PICK.into()
}

fn default_window_ids() -> Vec<String> {
    vec![crate::WINDOW_KIND_ID.to_string()]
}

/// 🏷️ The example a freshly created document was seeded from. `ArtifactApp::initial_snapshot` builds
/// that document out of [`crate::editor::puzzle3d::default_scene_snapshot`] — the Concrete Forest example —
/// so the config lane has to say so from the FIRST render. Defaulting it to `""` made a boot document
/// claim it came from no example at all, which is `export_snapshot`'s only input for the download name
/// (ticket 26/09/02/PUZZLE-3D-END-TO-END wave B30): Concrete Forest exported as the generic
/// `puzzle-3d.json` until the user switched examples at least once. `set_active_example("")` still
/// writes the empty id explicitly, so a deliberately blanked document keeps the generic name.
fn default_active_example_id() -> String {
    crate::PUZZLE3D_EXAMPLE_CONCRETE_FOREST.into()
}
//#endregion 🔖️Defaults

//#region 🔖️Camera
/// 🎥️ Session-only per-window viewport camera — never a document field (see `setCamera`'s
/// `ActionKind::View`): orbiting one window instance must never move a sibling's camera and must
/// never create a VCS edit.
#[derive(Clone, Debug, PartialEq, Default, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Puzzle3dCamera {
    #[value(default)]
    #[dsl(coord)]
    pub position: [f64; 3],
    #[value(default)]
    #[dsl(coord)]
    pub target: [f64; 3],
    #[value(default = "one_f64")]
    pub zoom: f64,
    #[value(default)]
    #[dsl(coord)]
    pub up: Option<[f64; 3]>,
    #[value(default)]
    #[dsl(block)]
    pub projection: WorldProjectionConfig,
}

/// 📐️ Distance from `camera.position` to `camera.target`, defaulting to the historic 30-unit orbit radius when degenerate.
pub fn puzzle3d_camera_distance(camera: &Puzzle3dCamera) -> f64 {
    let [dx, dy, dz] = [camera.position[0] - camera.target[0], camera.position[1] - camera.target[1], camera.position[2] - camera.target[2]];
    let distance = (dx * dx + dy * dy + dz * dz).sqrt();
    if distance > 1e-3 {
        distance
    } else {
        30.0
    }
}
//#endregion 🔖️Camera

//#region 🔖️Selection
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Puzzle3dSelectableKinds {
    #[value(default = "default_true")]
    pub objects: bool,
    #[value(default = "default_true")]
    pub vortices: bool,
    #[value(default = "default_true")]
    pub attractions: bool,
}

impl Default for Puzzle3dSelectableKinds {
    fn default() -> Self {
        Self { objects: true, vortices: true, attractions: true }
    }
}

/// 🎯️ Open per-vortex brush-candidate suggestion menu: a floating popup (Alt+right-click, armed brush) or the
/// "suggest" row's submenu inside the regular context menu (`submenu`).
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct Puzzle3dSuggestionMenu {
    pub x: f64,
    pub y: f64,
    #[value(default)]
    pub window_id: String,
    /// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: the target vortex full id this
    /// popup was opened on — previously implicit via `runtime.selection.vortex_ids`/
    /// `hovered_vortex_full_id`, now stored directly since selection is framework-owned and cannot be
    /// read back from `render` (see `puzzle3d_brush_target_vortex`'s doc comment).
    #[value(default)]
    pub vortex_full_id: String,
    /// 📂️ Listed as the context menu's "suggest" submenu (searching since the menu opened) rather than as its
    /// own floating popup.
    #[value(default)]
    pub submenu: bool,
}
//#endregion 🔖️Selection

//#region 🔖️Config
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct Puzzle3dRuntime {
    #[value(default)]
    pub suggestion_menu: Option<Puzzle3dSuggestionMenu>,
    #[value(default = "default_contact_tolerance")]
    pub contact_tolerance: f64,
    #[value(default = "default_fill_count")]
    pub fill_count: u32,
    #[value(default)]
    pub brush_candidate_index: usize,
    #[value(default)]
    pub object_kind_weights: HashMap<String, f64>,
    #[value(default)]
    pub vortex_kind_weights: HashMap<String, f64>,
    #[value(default = "default_true")]
    pub lod_automatic: bool,
    #[value(default)]
    pub lod_depth_variable: bool,
    #[value(default = "default_true")]
    pub grid_visible: bool,
    #[value(default = "default_manual_lod")]
    pub lod_manual: f64,
    #[value(default)]
    pub grid_snap_enabled: bool,
    #[value(default = "default_grid_spacing")]
    pub grid_spacing: f64,
    #[value(default)]
    pub selectable_kinds: Puzzle3dSelectableKinds,
    #[value(default)]
    pub engagement_input: String,
    /// 🖱️ How a viewport drag sweeps a selection: `PUZZLE3D_SELECTION_METHOD_PICK` (the default — a
    /// click picks, a drag sweeps an axis-aligned rectangle), `…_RECTANGLE` or `…_LASSO`, exactly the
    /// three the app's own `SelectionSpec` declares. Projected from [`Puzzle3dWindowConfig`], not from
    /// window transient scratch: the engagement bar's `pick`/`rectangle`/`lasso` verbs set it and it
    /// then OUTLIVES the activation that set it — `engagementAbort` deliberately leaves it alone, so
    /// pressing Escape never silently puts the marquee back to a shape the user did not ask for.
    /// `world_selection_json` hands it to `World3dHost.selection.method`.
    #[value(default = "default_selection_method")]
    pub selection_method: String,
    #[value(default = "default_proximity_radius")]
    pub proximity_radius: f64,
    #[value(default = "default_chunk_size")]
    pub chunk_size: f64,
    #[value(default = "default_voxel_dims")]
    pub voxel_dims: [u32; 3],
    /// 🎛️ Whether the transform gumball exposes translate (move axes + move planes).
    #[value(default = "default_true")]
    pub transform_move: bool,
    /// 🎛️ Whether the transform gumball exposes rotate handles.
    #[value(default = "default_true")]
    pub transform_rotate: bool,
    /// 🌀️ When to emit vortex markers: `PUZZLE3D_VORTEX_SHOW_ALWAYS` or `PUZZLE3D_VORTEX_SHOW_SELECTED`.
    #[value(default = "default_vortex_show")]
    pub vortex_show: String,
    /// 🧭️ How vortex direction arrows are drawn: `PUZZLE3D_VORTEX_DIRECTION_OUTWARDS` or `…_INWARDS`.
    #[value(default = "default_vortex_direction")]
    pub vortex_direction: String,
    #[value(default)]
    pub sun: WorldSunConfig,
    /// 🎥️ Session-only viewport camera composed from the exact window owner.
    #[value(default)]
    pub camera: Puzzle3dCamera,
    /// 🛠️ B1: the mode-level active tool (e.g. `"fill"`) — was host-pushed `view_state.active_tool_id`.
    #[value(default)]
    pub active_tool_id: Option<String>,
    /// 🪟️ B1: every window INSTANCE id currently open for this app — was host-pushed
    /// `view_state.window_instances`. Always contains at least the main window id (see `Default`
    /// below) so a freshly-loaded document still engages its one window.
    #[value(default = "default_window_ids")]
    pub window_ids: Vec<String>,
    /// 🏷️ Projected from [`Puzzle3dConfig::active_example_id`] — see its doc.
    #[value(default = "default_active_example_id")]
    pub active_example_id: String,
}

impl Default for Puzzle3dRuntime {
    /// 🎛️ Mirrors every `#[value(default = "...")]` above — `#[derive(Default)]` would silently ignore
    /// them and zero out fields like `contact_tolerance`/`selection_method`/`lod_automatic` in Rust-constructed runtimes.
    fn default() -> Self {
        Self {
            suggestion_menu: None,
            contact_tolerance: default_contact_tolerance(),
            fill_count: default_fill_count(),
            brush_candidate_index: 0,
            object_kind_weights: HashMap::new(),
            vortex_kind_weights: HashMap::new(),
            lod_automatic: default_true(),
            lod_depth_variable: false,
            grid_visible: default_true(),
            lod_manual: default_manual_lod(),
            grid_snap_enabled: false,
            grid_spacing: default_grid_spacing(),
            selectable_kinds: Puzzle3dSelectableKinds::default(),
            engagement_input: String::new(),
            selection_method: default_selection_method(),
            proximity_radius: default_proximity_radius(),
            chunk_size: default_chunk_size(),
            voxel_dims: default_voxel_dims(),
            transform_move: default_true(),
            transform_rotate: default_true(),
            vortex_show: default_vortex_show(),
            vortex_direction: default_vortex_direction(),
            sun: WorldSunConfig::default(),
            camera: Puzzle3dCamera::default(),
            active_tool_id: None,
            window_ids: default_window_ids(),
            active_example_id: default_active_example_id(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct Puzzle3dConfig {
    #[value(default = "default_fill_count")]
    pub fill_count: u32,
    #[value(default = "default_contact_tolerance")]
    pub contact_tolerance: f64,
    #[value(default)]
    pub object_kind_weights: HashMap<String, f64>,
    #[value(default)]
    pub vortex_kind_weights: HashMap<String, f64>,
    /// 🏷️ The example id the document was last loaded from — `concrete-forest`,
    /// `nakagin-capsule-tower`, or empty for a blank document. Document identity rather than a
    /// preference, and the only thing `export_snapshot` can name its download after: a
    /// `Puzzle3dSceneSnapshot` carries `schema`/`domain` only (both examples author the same pair), and
    /// `set_active_example` replaces the scene_snapshot wholesale, so nothing downstream of it remembers
    /// which example the user is looking at unless this field does. Defaults to
    /// [`default_active_example_id`] — the example `initial_snapshot` actually seeds the document
    /// from — never to the blank id.
    #[value(default = "default_active_example_id")]
    pub active_example_id: String,
}

impl Default for Puzzle3dConfig {
    fn default() -> Self {
        Self { fill_count: default_fill_count(), contact_tolerance: default_contact_tolerance(), object_kind_weights: HashMap::new(), vortex_kind_weights: HashMap::new(), active_example_id: default_active_example_id() }
    }
}

impl pack::snapshot::ArtifactDsl for Puzzle3dConfig {
    const EXTENSION: &'static str = "puzzle3dcfg";

    fn parse_dsl(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| semio_framework_diagnostic::TextError::from_value_error(error, semio_framework_diagnostic::TextSpan::at(1, 1)))
    }

    fn print_dsl(&self) -> String {
        semio_framework_pack_json::to_string_pretty(&semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(self)))
    }
}

impl pack::snapshot::ArtifactPack for Puzzle3dConfig {
    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        semio_framework_value::ToValue::to_value(self).encode_pack_with(options)
    }

    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let value = semio_framework_value::DslValue::decode_pack_with(bytes, options)?;
        semio_framework_value::FromValue::from_value(value).map_err(|error| store::PackError::from(error))
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> { Self::decode_pack_from_source_owned(source, options) }
}
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for Puzzle3dConfig {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}

impl store::ConfigRecord for Puzzle3dConfig {}

/// 🔺️ Sparse typed delta of the shared Puzzle 3D configuration: names only the fields a mutation changes.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct Puzzle3dConfigDiff {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub fill_count: Option<u32>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub contact_tolerance: Option<f64>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub object_kind_weights: Option<HashMap<String, f64>>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub vortex_kind_weights: Option<HashMap<String, f64>>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub active_example_id: Option<String>,
}

impl Puzzle3dConfigDiff {
    /// 🎯️ Every field set to `state`'s value.
    pub fn of(state: &Puzzle3dConfig) -> Self {
        Self { fill_count: Some(state.fill_count), contact_tolerance: Some(state.contact_tolerance), object_kind_weights: Some(state.object_kind_weights.clone()), vortex_kind_weights: Some(state.vortex_kind_weights.clone()), active_example_id: Some(state.active_example_id.clone()) }
    }
    /// ✂️ The named fields that differ from `base`.
    pub fn changed(&self, base: &Puzzle3dConfig) -> Self {
        Self { fill_count: self.fill_count.as_ref().filter(|value| **value != base.fill_count).cloned(), contact_tolerance: self.contact_tolerance.as_ref().filter(|value| **value != base.contact_tolerance).cloned(), object_kind_weights: self.object_kind_weights.as_ref().filter(|value| **value != base.object_kind_weights).cloned(), vortex_kind_weights: self.vortex_kind_weights.as_ref().filter(|value| **value != base.vortex_kind_weights).cloned(), active_example_id: self.active_example_id.as_ref().filter(|value| **value != base.active_example_id).cloned() }
    }
    /// ↩️ The named fields at the values `base` holds.
    pub fn restoring(&self, base: &Puzzle3dConfig) -> Self {
        Self { fill_count: self.fill_count.as_ref().map(|_| base.fill_count), contact_tolerance: self.contact_tolerance.as_ref().map(|_| base.contact_tolerance), object_kind_weights: self.object_kind_weights.as_ref().map(|_| base.object_kind_weights.clone()), vortex_kind_weights: self.vortex_kind_weights.as_ref().map(|_| base.vortex_kind_weights.clone()), active_example_id: self.active_example_id.as_ref().map(|_| base.active_example_id.clone()) }
    }
}

impl protocol::MutationDiff<Puzzle3dConfig> for Puzzle3dConfigDiff {


}

impl protocol::ColdMutationDiff<Puzzle3dConfig> for Puzzle3dConfigDiff {
    fn absorb(&mut self, other: Self) {
        if other.fill_count.is_some() {
            self.fill_count = other.fill_count;
        }
        if other.contact_tolerance.is_some() {
            self.contact_tolerance = other.contact_tolerance;
        }
        if other.object_kind_weights.is_some() {
            self.object_kind_weights = other.object_kind_weights;
        }
        if other.vortex_kind_weights.is_some() {
            self.vortex_kind_weights = other.vortex_kind_weights;
        }
        if other.active_example_id.is_some() {
            self.active_example_id = other.active_example_id;
        }
    }

    fn apply(&self, next: &mut Puzzle3dConfig, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        if let Some(value) = &self.fill_count {
            next.fill_count = *value;
        }
        if let Some(value) = &self.contact_tolerance {
            next.contact_tolerance = *value;
        }
        if let Some(value) = &self.object_kind_weights {
            next.object_kind_weights = value.clone();
        }
        if let Some(value) = &self.vortex_kind_weights {
            next.vortex_kind_weights = value.clone();
        }
        if let Some(value) = &self.active_example_id {
            next.active_example_id = value.clone();
        }
        Ok(())
    }
}

impl protocol::DiffAlgebra<Puzzle3dConfig> for Puzzle3dConfigDiff {

    fn is_empty(&self) -> bool {
        self.fill_count.is_none() && self.contact_tolerance.is_none() && self.object_kind_weights.is_none() && self.vortex_kind_weights.is_none() && self.active_example_id.is_none()
    }
}

impl protocol::ColdDiffAlgebra<Puzzle3dConfig> for Puzzle3dConfigDiff {
    fn inverse(&self, base: &Puzzle3dConfig) -> Self {
        self.restoring(base)
    }
}

impl Puzzle3dConfig {
    /// 🔁️ One field mutation per field `next` changes — the config's event vocabulary, never a whole-config restore.
    pub fn mutations_to(&self, next: &Puzzle3dConfig) -> Vec<Puzzle3dConfigMutation> {
        let mut mutations = Vec::new();
        if self.fill_count != next.fill_count {
            mutations.push(Puzzle3dConfigMutation::SetFillCount(Puzzle3dConfigSetFillCount{ count: next.fill_count }));
        }
        if self.contact_tolerance != next.contact_tolerance {
            mutations.push(Puzzle3dConfigMutation::SetContactTolerance(Puzzle3dConfigSetContactTolerance{ value: next.contact_tolerance }));
        }
        if self.object_kind_weights != next.object_kind_weights {
            mutations.push(Puzzle3dConfigMutation::SetObjectKindWeights(Puzzle3dConfigSetObjectKindWeights::from_map(&next.object_kind_weights)));
        }
        if self.vortex_kind_weights != next.vortex_kind_weights {
            mutations.push(Puzzle3dConfigMutation::SetVortexKindWeights(Puzzle3dConfigSetVortexKindWeights::from_map(&next.vortex_kind_weights)));
        }
        if self.active_example_id != next.active_example_id {
            mutations.push(Puzzle3dConfigMutation::SetActiveExampleId(Puzzle3dConfigSetActiveExampleId{ value: next.active_example_id.clone() }));
        }
        mutations
    }
}

//#endregion 🔖️Config

//#region 🔖️ConfigMutation
/// 🎚️ One kind-weight row of a weights payload: the wire form of a `kind id -> weight` map entry, sorted by id.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[dsl(keyword = "kind-weight")]
pub struct Puzzle3dKindWeightRow {
    pub id: String,
    pub weight: f64,
}

fn kind_weight_rows(map: &HashMap<String, f64>) -> Vec<Puzzle3dKindWeightRow> {
    let mut rows: Vec<Puzzle3dKindWeightRow> = map.iter().map(|(id, weight)| Puzzle3dKindWeightRow { id: id.clone(), weight: *weight }).collect();
    rows.sort_by(|a, b| a.id.cmp(&b.id));
    rows
}

fn kind_weight_map(rows: &[Puzzle3dKindWeightRow]) -> HashMap<String, f64> {
    rows.iter().map(|row| (row.id.clone(), row.weight)).collect()
}

/// 🎚️ Payload of [`Puzzle3dConfigMutation::SetFillCount`]; the record keeps the variant's wire fields byte-identical.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[dsl(keyword = "set-fill-count")]
pub struct Puzzle3dConfigSetFillCount {
    pub count: u32,
}

/// 🎚️ Payload of [`Puzzle3dConfigMutation::SetContactTolerance`]; the record keeps the variant's wire fields byte-identical.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[dsl(keyword = "set-contact-tolerance")]
pub struct Puzzle3dConfigSetContactTolerance {
    pub value: f64,
}

/// 🎚️ Payload of [`Puzzle3dConfigMutation::SetObjectKindWeights`]; the record keeps the variant's wire fields byte-identical.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[dsl(keyword = "set-object-kind-weights")]
pub struct Puzzle3dConfigSetObjectKindWeights {
    pub value: Vec<Puzzle3dKindWeightRow>,
}

impl Puzzle3dConfigSetObjectKindWeights {
    pub fn from_map(map: &HashMap<String, f64>) -> Self {
        Self { value: kind_weight_rows(map) }
    }

    pub fn to_map(&self) -> HashMap<String, f64> {
        kind_weight_map(&self.value)
    }
}

/// 🎚️ Payload of [`Puzzle3dConfigMutation::SetVortexKindWeights`]; the record keeps the variant's wire fields byte-identical.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[dsl(keyword = "set-vortex-kind-weights")]
pub struct Puzzle3dConfigSetVortexKindWeights {
    pub value: Vec<Puzzle3dKindWeightRow>,
}

impl Puzzle3dConfigSetVortexKindWeights {
    pub fn from_map(map: &HashMap<String, f64>) -> Self {
        Self { value: kind_weight_rows(map) }
    }

    pub fn to_map(&self) -> HashMap<String, f64> {
        kind_weight_map(&self.value)
    }
}

/// 🎚️ Payload of [`Puzzle3dConfigMutation::SetActiveExampleId`]; the record keeps the variant's wire fields byte-identical.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[dsl(keyword = "set-active-example-id")]
pub struct Puzzle3dConfigSetActiveExampleId {
    pub value: String,
}

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum Puzzle3dConfigMutation {
    SetFillCount(Puzzle3dConfigSetFillCount),
    SetContactTolerance(Puzzle3dConfigSetContactTolerance),
    SetObjectKindWeights(Puzzle3dConfigSetObjectKindWeights),
    SetVortexKindWeights(Puzzle3dConfigSetVortexKindWeights),
    SetActiveExampleId(Puzzle3dConfigSetActiveExampleId),
}

impl protocol::Mutation<Puzzle3dConfig> for Puzzle3dConfigMutation {
    type Diff = Puzzle3dConfigDiff;

    fn may_emit_foreign_steps(&self) -> bool {
        false
    }

    const DESCRIPTORS: &'static [protocol::MutationLeafDescriptor] = &[
        protocol::MutationLeafDescriptor { schema_version: 1, owner: "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config", semantic_kind: "set-fill-count", display_name: "Set Puzzle 3D Fill Count", emoji: "🎚️", aggregate_variant: "SetFillCount", payload_schema: "puzzle.3dconfig", text_opcode: None, binary_tag: None, invertibility: protocol::MutationInvertibility::ExplicitMutation, diff_participation: protocol::MutationDiffParticipation::Detect, outcome_classes: &[protocol::MutationOutcomeClass::Applied], composition: protocol::MutationComposition::Atomic, required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema] },
        protocol::MutationLeafDescriptor { schema_version: 1, owner: "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config", semantic_kind: "set-contact-tolerance", display_name: "Set Puzzle 3D Overlap Budget", emoji: "🎚️", aggregate_variant: "SetContactTolerance", payload_schema: "puzzle.3dconfig", text_opcode: None, binary_tag: None, invertibility: protocol::MutationInvertibility::ExplicitMutation, diff_participation: protocol::MutationDiffParticipation::Detect, outcome_classes: &[protocol::MutationOutcomeClass::Applied], composition: protocol::MutationComposition::Atomic, required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema] },
        protocol::MutationLeafDescriptor { schema_version: 1, owner: "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config", semantic_kind: "set-object-kind-weights", display_name: "Set Puzzle 3D Object Kind Weights", emoji: "🎚️", aggregate_variant: "SetObjectKindWeights", payload_schema: "puzzle.3dconfig", text_opcode: None, binary_tag: None, invertibility: protocol::MutationInvertibility::ExplicitMutation, diff_participation: protocol::MutationDiffParticipation::Detect, outcome_classes: &[protocol::MutationOutcomeClass::Applied], composition: protocol::MutationComposition::Atomic, required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema] },
        protocol::MutationLeafDescriptor { schema_version: 1, owner: "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config", semantic_kind: "set-vortex-kind-weights", display_name: "Set Puzzle 3D Vortex Kind Weights", emoji: "🎚️", aggregate_variant: "SetVortexKindWeights", payload_schema: "puzzle.3dconfig", text_opcode: None, binary_tag: None, invertibility: protocol::MutationInvertibility::ExplicitMutation, diff_participation: protocol::MutationDiffParticipation::Detect, outcome_classes: &[protocol::MutationOutcomeClass::Applied], composition: protocol::MutationComposition::Atomic, required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema] },
        protocol::MutationLeafDescriptor { schema_version: 1, owner: "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config", semantic_kind: "set-active-example-id", display_name: "Set Puzzle 3D Active Example", emoji: "🎚️", aggregate_variant: "SetActiveExampleId", payload_schema: "puzzle.3dconfig", text_opcode: None, binary_tag: None, invertibility: protocol::MutationInvertibility::ExplicitMutation, diff_participation: protocol::MutationDiffParticipation::Detect, outcome_classes: &[protocol::MutationOutcomeClass::Applied], composition: protocol::MutationComposition::Atomic, required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema] },
    ];

    fn descriptor(&self) -> &'static protocol::MutationLeafDescriptor {
        match self {
            Self::SetFillCount(Puzzle3dConfigSetFillCount{ .. }) => &Self::DESCRIPTORS[0],
            Self::SetContactTolerance(Puzzle3dConfigSetContactTolerance{ .. }) => &Self::DESCRIPTORS[1],
            Self::SetObjectKindWeights(Puzzle3dConfigSetObjectKindWeights{ .. }) => &Self::DESCRIPTORS[2],
            Self::SetVortexKindWeights(Puzzle3dConfigSetVortexKindWeights{ .. }) => &Self::DESCRIPTORS[3],
            Self::SetActiveExampleId(Puzzle3dConfigSetActiveExampleId{ .. }) => &Self::DESCRIPTORS[4],
        }
    }




}

impl protocol::ColdMutation<Puzzle3dConfig> for Puzzle3dConfigMutation {
    type ReferenceDiff = Puzzle3dConfigDiff;
    fn diff(&self, base: &Puzzle3dConfig) -> protocol::MutationOutcome<Puzzle3dConfigDiff> {
        let diff = match self {
            Self::SetFillCount(Puzzle3dConfigSetFillCount{ count }) => Puzzle3dConfigDiff { fill_count: (count != &base.fill_count).then_some(*count), ..Default::default() },
            Self::SetContactTolerance(Puzzle3dConfigSetContactTolerance{ value }) => Puzzle3dConfigDiff { contact_tolerance: (value != &base.contact_tolerance).then_some(*value), ..Default::default() },
            Self::SetObjectKindWeights(Puzzle3dConfigSetObjectKindWeights{ value }) => Puzzle3dConfigDiff { object_kind_weights: { let map = kind_weight_map(value); (map != base.object_kind_weights).then_some(map) }, ..Default::default() },
            Self::SetVortexKindWeights(Puzzle3dConfigSetVortexKindWeights{ value }) => Puzzle3dConfigDiff { vortex_kind_weights: { let map = kind_weight_map(value); (map != base.vortex_kind_weights).then_some(map) }, ..Default::default() },
            Self::SetActiveExampleId(Puzzle3dConfigSetActiveExampleId{ value }) => Puzzle3dConfigDiff { active_example_id: (value != &base.active_example_id).then(|| value.clone()), ..Default::default() },
        };
        if protocol::DiffAlgebra::<Puzzle3dConfig>::is_empty(&diff) {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", "The configuration already holds this value.");
        }
        protocol::MutationOutcome::new(diff)
    }
    fn inverse(&self, base: &Puzzle3dConfig) -> Result<Vec<Self>, semio_framework_value::ValueError> {
        Ok(vec![match self {
            Self::SetFillCount(Puzzle3dConfigSetFillCount{ .. }) => Self::SetFillCount(Puzzle3dConfigSetFillCount{ count: base.fill_count }),
            Self::SetContactTolerance(Puzzle3dConfigSetContactTolerance{ .. }) => Self::SetContactTolerance(Puzzle3dConfigSetContactTolerance{ value: base.contact_tolerance }),
            Self::SetObjectKindWeights(Puzzle3dConfigSetObjectKindWeights{ .. }) => Self::SetObjectKindWeights(Puzzle3dConfigSetObjectKindWeights::from_map(&base.object_kind_weights)),
            Self::SetVortexKindWeights(Puzzle3dConfigSetVortexKindWeights{ .. }) => Self::SetVortexKindWeights(Puzzle3dConfigSetVortexKindWeights::from_map(&base.vortex_kind_weights)),
            Self::SetActiveExampleId(Puzzle3dConfigSetActiveExampleId{ .. }) => Self::SetActiveExampleId(Puzzle3dConfigSetActiveExampleId{ value: base.active_example_id.clone() }),
        }])
    }
}

impl protocol::OpBinary for Puzzle3dConfigMutation {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        dsl::variants_binary::encode_op(self)
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        dsl::variants_binary::decode_op(bytes)
    }
}
semio_os_kernel::original_ordinal_operation_receiving!(Puzzle3dConfigMutation);
impl protocol::OpText for Puzzle3dConfigMutation {
    fn print_op(&self) -> String { semio_framework_pack_json::to_json_string(self) }
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> { semio_framework_pack_json::from_json_str(line, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| semio_framework_diagnostic::TextError::from_value_error(error, semio_framework_diagnostic::TextSpan::at(1, 1))) }
}
//#endregion 🔖️ConfigMutation

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

pub const PUZZLE3D_EXAMPLE_CONCRETE_FOREST: &str = "concrete-forest";

pub const PUZZLE3D_EXAMPLE_NAKAGIN: &str = "nakagin-capsule-tower";

/// 🌀️ Window option: emit every object's vortices into the 3D scene.
pub const PUZZLE3D_VORTEX_SHOW_ALWAYS: &str = "always";

/// 🌀️ Window option: emit vortices only for hovered/selected objects (and vortex-only hover/selection).
pub const PUZZLE3D_VORTEX_SHOW_SELECTED: &str = "selected";

/// 🧭️ Window option: arrow tip points away from the vortex point along `direction`.
pub const PUZZLE3D_VORTEX_DIRECTION_OUTWARDS: &str = "outwards";

/// 🧭️ Window option: arrow tip ends on the vortex point; shaft starts at `point - direction * length`.
pub const PUZZLE3D_VORTEX_DIRECTION_INWARDS: &str = "inwards";

/// 🖱️ Viewport marquee method: a plain click picks, a drag sweeps an axis-aligned rectangle. The
/// three values below are exactly `protocol::SelectionMethod`'s wire spellings, which is what
/// `World3dHost` reads out of the scene's `selection.method` to choose the marquee shape and its
/// coverage rule.
pub const PUZZLE3D_SELECTION_METHOD_PICK: &str = "pick";

/// 🖱️ Viewport marquee method: rectangle sweep.
pub const PUZZLE3D_SELECTION_METHOD_RECTANGLE: &str = "rectangle";

/// 🖱️ Viewport marquee method: free-hand lasso polygon.
pub const PUZZLE3D_SELECTION_METHOD_LASSO: &str = "lasso";

pub const WINDOW_KIND_ID: &str = "puzzle3d-main";

//#region 🌳️Modules
#[path = "🧬️schema/🦀️.rs"]
pub mod schema;
//#endregion 🌳️Modules
