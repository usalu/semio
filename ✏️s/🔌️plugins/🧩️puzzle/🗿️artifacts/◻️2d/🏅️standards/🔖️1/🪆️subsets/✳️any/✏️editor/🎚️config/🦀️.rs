//! 🎛️ Puzzle 2D shared app preferences and the internal runtime assembled with one exact window.
//!
//! 🪟️ `Puzzle2dConfig` contains the shared generator weights and the fill tool's requested count (the
//! `ToolRunJobRequest` a fill run is built from carries it). Camera, LOD, grid, engagement input and
//! brush candidates belong to `🪟️window`; document cameras only seed a new
//! exact window and never receive live view updates.

use std::collections::BTreeMap;

//#region 🪟️WindowKinds
/// 👁️ The overview window kind of the edit mode: the whole board at automatic level of detail.
pub const PUZZLE2D_OVERVIEW_BODY_KEY: &str = "puzzle2d.play.overview";
pub const PUZZLE2D_DETAIL_BODY_KEY: &str = "puzzle2d.play.detail";
pub const PUZZLE2D_SELECTION_BODY_KEY: &str = "puzzle2d.play.selection";
pub const PUZZLE2D_WINDOW_BODY_KEYS: [&str; 3] = [PUZZLE2D_OVERVIEW_BODY_KEY, PUZZLE2D_DETAIL_BODY_KEY, PUZZLE2D_SELECTION_BODY_KEY];
pub const PUZZLE2D_SELECT_UTILITY_ID: &str = "select";
pub const PUZZLE2D_PLAY_BODY_LAYERS: &str = "puzzle2d.play.layers";
pub const PUZZLE2D_PLAY_BODY_PROPERTIES: &str = "puzzle2d.play.properties";
pub const PUZZLE2D_OVERVIEW_WINDOW_KIND_ID: &str = "2d-overview";

/// 🔍️ The detail window kind of the edit mode: a zoomed board at the fixed detail tier.
pub const PUZZLE2D_DETAIL_WINDOW_KIND_ID: &str = "2d-detail";

/// 🎯️ The selection window kind of the edit mode: the board framed on the current selection.
pub const PUZZLE2D_SELECTION_WINDOW_KIND_ID: &str = "2d-selection";
//#endregion 🪟️WindowKinds

//#region 🔖️Defaults
/// 📶️ Defines the artifact-local board suggestion offset without a styling dependency.
pub const PUZZLE2D_DEFAULT_SUGGESTION_OFFSET: f64 = 80.0;

/// 🚧️ World units a brush/fill placement footprint is GROWN by before it is tested against the head —
/// the 2d twin of puzzle3d's `contact_tolerance`, so a placement that merely grazes a neighbour is
/// refused instead of drawn overlapping by a hairline.
pub const PUZZLE2D_DEFAULT_CONTACT_TOLERANCE: f64 = 0.0;
/// 🫂️ World units of footprint overlap a brush/fill placement may SPEND before it counts as a
/// collision. It is the inverse of the tolerance and the two net out (`tolerance - budget`), so a
/// dense board can be packed deliberately without disabling collision testing.
pub const PUZZLE2D_DEFAULT_BRUSH_PLACEMENT_OVERLAP_BUDGET: f64 = 0.0;

/// 🧲️ Board units within which a dropped node's open handle auto-connects to a compatible open
/// handle — the 2d twin of puzzle3d's `proximity_radius`. Half a default node radius (24), so a drop
/// that visually touches snaps and a drop a node-width away does not.
pub const PUZZLE2D_DEFAULT_PROXIMITY_RADIUS: f64 = 12.0;

fn default_proximity_radius() -> f64 {
    PUZZLE2D_DEFAULT_PROXIMITY_RADIUS
}

fn default_contact_tolerance() -> f64 {
    PUZZLE2D_DEFAULT_CONTACT_TOLERANCE
}

fn default_brush_placement_overlap_budget() -> f64 {
    PUZZLE2D_DEFAULT_BRUSH_PLACEMENT_OVERLAP_BUDGET
}

fn default_grid_factor() -> f64 {
    1.0
}

/// 🖍️ The Area Brush paints a one-by-one grid cell until the utility's own steppers widen it — the
/// 2d twin of puzzle3d's `default_voxel_dims`.
pub const PUZZLE2D_DEFAULT_AREA_BRUSH_EXTENT: f64 = 1.0;

fn default_area_brush_extent() -> f64 {
    PUZZLE2D_DEFAULT_AREA_BRUSH_EXTENT
}

fn default_suggestion_offset() -> f64 {
    PUZZLE2D_DEFAULT_SUGGESTION_OFFSET
}

/// 📶️ Overview/selection default to automatic LOD; detail defaults to a fixed "detail" tier, matching the pre-migration triptych.
fn default_lod_mode_by_pane() -> BTreeMap<String, String> {
    BTreeMap::from([
        (crate::editor::puzzle2d::config::PUZZLE2D_OVERVIEW_WINDOW_KIND_ID.to_string(), crate::editor::puzzle2d::config::PUZZLE2D_LOD_MODE_AUTOMATIC.to_string()),
        (crate::editor::puzzle2d::config::PUZZLE2D_DETAIL_WINDOW_KIND_ID.to_string(), "detail".to_string()),
        (crate::editor::puzzle2d::config::PUZZLE2D_SELECTION_WINDOW_KIND_ID.to_string(), crate::editor::puzzle2d::config::PUZZLE2D_LOD_MODE_AUTOMATIC.to_string()),
    ])
}

fn default_camera_zoom() -> f64 {
    1.0
}

/// 🪣️ The fill count a fresh board offers — see `modes::edit::tools::fill`.
fn default_fill_count() -> u32 {
    crate::editor::puzzle2d::config::PUZZLE2D_DEFAULT_FILL_COUNT
}

//#endregion 🔖️Defaults

//#region 🔖️Config
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue)]
#[value(rename_all = "camelCase")]
pub struct Puzzle2dPlayRuntime {
    #[value(default)]
    pub camera_x: f64,
    #[value(default)]
    pub camera_y: f64,
    #[value(default = "default_camera_zoom")]
    pub camera_zoom: f64,
    #[value(default = "default_lod_mode_by_pane")]
    pub lod_mode_by_pane: BTreeMap<String, String>,
    #[value(default)]
    pub engagement_input_by_pane: BTreeMap<String, String>,
    #[value(default)]
    pub brush_candidate_index: usize,
    #[value(default)]
    pub brush_candidates: Vec<semio_framework_value::DslValue>,
    #[value(default)]
    pub brush_candidate_source_handle_id: String,
    #[value(default)]
    pub suggestion_menu: Option<Puzzle2dSuggestionMenu>,
    #[value(default = "default_fill_count")]
    pub fill_count: u32,
    #[value(default)]
    pub grid_snap_enabled: bool,
    #[value(default = "default_grid_factor")]
    pub grid_factor: f64,
    #[value(default = "default_suggestion_offset")]
    pub suggestion_offset: f64,
    #[value(default = "default_proximity_radius")]
    pub proximity_radius: f64,
    #[value(default)]
    pub grid_visible: bool,
    /// 🖍️ Area Brush extent in grid cells — the 2d twin of puzzle3d's `voxel_dims`, one stepper per
    /// board axis. Alt+click paints a region this many grid cells wide and high.
    #[value(default = "default_area_brush_extent")]
    pub area_brush_width: f64,
    #[value(default = "default_area_brush_extent")]
    pub area_brush_height: f64,
    /// 🕹️ Gumball move handle — the board's native node drag. Composed by `setTransformGumballFlag`.
    #[value(default = "transform_flag_default")]
    pub transform_move: bool,
    /// 🔄️ Gumball rotate ring. Scale is deliberately absent: a node's size comes from its kind catalog.
    #[value(default = "transform_flag_default")]
    pub transform_rotate: bool,
    #[value(default)]
    pub selectable_kinds: Puzzle2dSelectableKinds,
    #[value(default = "default_contact_tolerance")]
    pub contact_tolerance: f64,
    #[value(default = "default_brush_placement_overlap_budget")]
    pub brush_placement_overlap_budget: f64,
    #[value(default)]
    pub node_kind_weights: BTreeMap<String, f64>,
    #[value(default)]
    pub handle_kind_weights: BTreeMap<String, f64>,
}

/// 💡️ The one-shot handle-suggestions popup this window has open: where it hangs (viewport pixels),
/// which exact window instance owns it, and the handle whose candidate page it lists. `None` is the
/// closed state — the 2d twin of puzzle3d's `Puzzle3dSuggestionMenu`. Per-gesture scratch, so it
/// lives on the window transient and never on a persisted config.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct Puzzle2dSuggestionMenu {
    #[value(default)]
    pub x: f64,
    #[value(default)]
    pub y: f64,
    #[value(default)]
    pub window_id: String,
    #[value(default)]
    pub handle_id: String,
}

/// 🎯️ Which granularity a pick may even reach — the 2d twin of puzzle3d's
/// `selectable_kinds{objects,vortices,attractions}`, one flag per `vortex`-domain granularity.
#[derive(Clone, Copy, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue)]
#[value(rename_all = "camelCase")]
pub struct Puzzle2dSelectableKinds {
    #[value(default = "selectable_default")]
    pub nodes: bool,
    #[value(default = "selectable_default")]
    pub handles: bool,
    #[value(default = "selectable_default")]
    pub edges: bool,
}

fn selectable_default() -> bool {
    true
}

/// 🕹️ Both gumball handles start composed, matching puzzle-3d's `transform_move`/`transform_rotate`.
fn transform_flag_default() -> bool {
    true
}

impl Default for Puzzle2dSelectableKinds {
    fn default() -> Self {
        Self { nodes: true, handles: true, edges: true }
    }
}

impl Default for Puzzle2dPlayRuntime {
    fn default() -> Self {
        Self {
            camera_x: 0.0,
            camera_y: 0.0,
            camera_zoom: default_camera_zoom(),
            lod_mode_by_pane: default_lod_mode_by_pane(),
            engagement_input_by_pane: BTreeMap::new(),
            brush_candidate_index: 0,
            brush_candidates: Vec::new(),
            brush_candidate_source_handle_id: String::new(),
            suggestion_menu: None,
            fill_count: default_fill_count(),
            grid_snap_enabled: false,
            grid_factor: default_grid_factor(),
            suggestion_offset: default_suggestion_offset(),
            proximity_radius: default_proximity_radius(),
            area_brush_width: default_area_brush_extent(),
            area_brush_height: default_area_brush_extent(),
            grid_visible: true,
            transform_move: transform_flag_default(),
            transform_rotate: transform_flag_default(),
            selectable_kinds: Puzzle2dSelectableKinds::default(),
            contact_tolerance: default_contact_tolerance(),
            brush_placement_overlap_budget: default_brush_placement_overlap_budget(),
            node_kind_weights: BTreeMap::new(),
            handle_kind_weights: BTreeMap::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct Puzzle2dConfig {
    #[value(default)]
    pub node_kind_weights: BTreeMap<String, f64>,
    #[value(default)]
    pub handle_kind_weights: BTreeMap<String, f64>,
    #[value(default = "default_fill_count")]
    pub fill_count: u32,
    #[value(default = "default_contact_tolerance")]
    pub contact_tolerance: f64,
    #[value(default = "default_brush_placement_overlap_budget")]
    pub brush_placement_overlap_budget: f64,
}

impl Default for Puzzle2dConfig {
    fn default() -> Self {
        Self {
            node_kind_weights: BTreeMap::new(),
            handle_kind_weights: BTreeMap::new(),
            fill_count: default_fill_count(),
            contact_tolerance: default_contact_tolerance(),
            brush_placement_overlap_budget: default_brush_placement_overlap_budget(),
        }
    }
}

impl pack::snapshot::ArtifactDsl for Puzzle2dConfig {
    const EXTENSION: &'static str = "puzzle2dcfg";

    fn parse_dsl(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| semio_framework_diagnostic::TextError::from_value_error(error, semio_framework_diagnostic::TextSpan::at(1, 1)))
    }

    fn print_dsl(&self) -> String {
        semio_framework_pack_json::to_string_pretty(&semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(self)))
    }
}

impl pack::snapshot::ArtifactPack for Puzzle2dConfig {
    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        semio_framework_value::ToValue::to_value(self).encode_pack_with(options)
    }

    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let value = semio_framework_value::DslValue::decode_pack_with(bytes, options)?;
        semio_framework_value::FromValue::from_value(value).map_err(|error| store::PackError::from(error))
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> { Self::decode_pack_from_source_owned(source, options) }
}
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for Puzzle2dConfig {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}

impl store::ConfigRecord for Puzzle2dConfig {}

/// 🔺️ Sparse typed delta of the shared Puzzle 2D configuration: names only the fields a mutation changes.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue)]
#[value(rename_all = "camelCase", default)]
pub struct Puzzle2dConfigDiff {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub node_kind_weights: Option<BTreeMap<String, f64>>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub handle_kind_weights: Option<BTreeMap<String, f64>>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub fill_count: Option<u32>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub contact_tolerance: Option<f64>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub brush_placement_overlap_budget: Option<f64>,
}

impl Puzzle2dConfigDiff {
    /// 🎯️ Every field set to `state`'s value.
    pub fn of(state: &Puzzle2dConfig) -> Self {
        Self { node_kind_weights: Some(state.node_kind_weights.clone()), handle_kind_weights: Some(state.handle_kind_weights.clone()), fill_count: Some(state.fill_count), contact_tolerance: Some(state.contact_tolerance), brush_placement_overlap_budget: Some(state.brush_placement_overlap_budget) }
    }
    /// ✂️ The named fields that differ from `base`.
    pub fn changed(&self, base: &Puzzle2dConfig) -> Self {
        Self { node_kind_weights: self.node_kind_weights.as_ref().filter(|value| **value != base.node_kind_weights).cloned(), handle_kind_weights: self.handle_kind_weights.as_ref().filter(|value| **value != base.handle_kind_weights).cloned(), fill_count: self.fill_count.as_ref().filter(|value| **value != base.fill_count).cloned(), contact_tolerance: self.contact_tolerance.as_ref().filter(|value| **value != base.contact_tolerance).cloned(), brush_placement_overlap_budget: self.brush_placement_overlap_budget.as_ref().filter(|value| **value != base.brush_placement_overlap_budget).cloned() }
    }
    /// ↩️ The named fields at the values `base` holds.
    pub fn restoring(&self, base: &Puzzle2dConfig) -> Self {
        Self { node_kind_weights: self.node_kind_weights.as_ref().map(|_| base.node_kind_weights.clone()), handle_kind_weights: self.handle_kind_weights.as_ref().map(|_| base.handle_kind_weights.clone()), fill_count: self.fill_count.as_ref().map(|_| base.fill_count), contact_tolerance: self.contact_tolerance.as_ref().map(|_| base.contact_tolerance), brush_placement_overlap_budget: self.brush_placement_overlap_budget.as_ref().map(|_| base.brush_placement_overlap_budget) }
    }
}

impl protocol::MutationDiff<Puzzle2dConfig> for Puzzle2dConfigDiff {


}

impl protocol::ColdMutationDiff<Puzzle2dConfig> for Puzzle2dConfigDiff {
    fn absorb(&mut self, other: Self) {
        if other.node_kind_weights.is_some() {
            self.node_kind_weights = other.node_kind_weights;
        }
        if other.handle_kind_weights.is_some() {
            self.handle_kind_weights = other.handle_kind_weights;
        }
        if other.fill_count.is_some() {
            self.fill_count = other.fill_count;
        }
        if other.contact_tolerance.is_some() {
            self.contact_tolerance = other.contact_tolerance;
        }
        if other.brush_placement_overlap_budget.is_some() {
            self.brush_placement_overlap_budget = other.brush_placement_overlap_budget;
        }
    }

    fn apply(&self, next: &mut Puzzle2dConfig, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        if let Some(value) = &self.node_kind_weights {
            next.node_kind_weights = value.clone();
        }
        if let Some(value) = &self.handle_kind_weights {
            next.handle_kind_weights = value.clone();
        }
        if let Some(value) = &self.fill_count {
            next.fill_count = *value;
        }
        if let Some(value) = &self.contact_tolerance {
            next.contact_tolerance = *value;
        }
        if let Some(value) = &self.brush_placement_overlap_budget {
            next.brush_placement_overlap_budget = *value;
        }
        Ok(())
    }
}

impl protocol::DiffAlgebra<Puzzle2dConfig> for Puzzle2dConfigDiff {

    fn is_empty(&self) -> bool {
        self.node_kind_weights.is_none() && self.handle_kind_weights.is_none() && self.fill_count.is_none() && self.contact_tolerance.is_none() && self.brush_placement_overlap_budget.is_none()
    }
}

impl protocol::ColdDiffAlgebra<Puzzle2dConfig> for Puzzle2dConfigDiff {
    fn inverse(&self, base: &Puzzle2dConfig) -> Self {
        self.restoring(base)
    }
}

impl Puzzle2dConfig {
    /// 🔁️ One field mutation per field `next` changes — the config's event vocabulary, never a whole-config restore.
    pub fn mutations_to(&self, next: &Puzzle2dConfig) -> Vec<Puzzle2dConfigMutation> {
        let mut mutations = Vec::new();
        if self.node_kind_weights != next.node_kind_weights {
            mutations.push(Puzzle2dConfigMutation::SetNodeKindWeights(Puzzle2dConfigSetNodeKindWeights::from_map(&next.node_kind_weights)));
        }
        if self.handle_kind_weights != next.handle_kind_weights {
            mutations.push(Puzzle2dConfigMutation::SetHandleKindWeights(Puzzle2dConfigSetHandleKindWeights::from_map(&next.handle_kind_weights)));
        }
        if self.fill_count != next.fill_count {
            mutations.push(Puzzle2dConfigMutation::SetFillCount(Puzzle2dConfigSetFillCount{ value: next.fill_count }));
        }
        if self.contact_tolerance != next.contact_tolerance {
            mutations.push(Puzzle2dConfigMutation::SetContactTolerance(Puzzle2dConfigSetContactTolerance{ value: next.contact_tolerance }));
        }
        if self.brush_placement_overlap_budget != next.brush_placement_overlap_budget {
            mutations.push(Puzzle2dConfigMutation::SetBrushPlacementOverlapBudget(Puzzle2dConfigSetBrushPlacementOverlapBudget{ value: next.brush_placement_overlap_budget }));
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
pub struct Puzzle2dKindWeightRow {
    pub id: String,
    pub weight: f64,
}

fn kind_weight_rows(map: &BTreeMap<String, f64>) -> Vec<Puzzle2dKindWeightRow> {
    map.iter().map(|(id, weight)| Puzzle2dKindWeightRow { id: id.clone(), weight: *weight }).collect()
}

fn kind_weight_map(rows: &[Puzzle2dKindWeightRow]) -> BTreeMap<String, f64> {
    rows.iter().map(|row| (row.id.clone(), row.weight)).collect()
}

/// 🎚️ Payload of [`Puzzle2dConfigMutation::SetNodeKindWeights`]; the record keeps the variant's wire fields byte-identical.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[dsl(keyword = "set-node-kind-weights")]
pub struct Puzzle2dConfigSetNodeKindWeights {
    pub value: Vec<Puzzle2dKindWeightRow>,
}

impl Puzzle2dConfigSetNodeKindWeights {
    pub fn from_map(map: &BTreeMap<String, f64>) -> Self {
        Self { value: kind_weight_rows(map) }
    }

    pub fn to_map(&self) -> BTreeMap<String, f64> {
        kind_weight_map(&self.value)
    }
}

/// 🎚️ Payload of [`Puzzle2dConfigMutation::SetHandleKindWeights`]; the record keeps the variant's wire fields byte-identical.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[dsl(keyword = "set-handle-kind-weights")]
pub struct Puzzle2dConfigSetHandleKindWeights {
    pub value: Vec<Puzzle2dKindWeightRow>,
}

impl Puzzle2dConfigSetHandleKindWeights {
    pub fn from_map(map: &BTreeMap<String, f64>) -> Self {
        Self { value: kind_weight_rows(map) }
    }

    pub fn to_map(&self) -> BTreeMap<String, f64> {
        kind_weight_map(&self.value)
    }
}

/// 🎚️ Payload of [`Puzzle2dConfigMutation::SetFillCount`]; the record keeps the variant's wire fields byte-identical.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[dsl(keyword = "set-fill-count")]
pub struct Puzzle2dConfigSetFillCount {
    pub value: u32,
}

/// 🎚️ Payload of [`Puzzle2dConfigMutation::SetContactTolerance`]; the record keeps the variant's wire fields byte-identical.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[dsl(keyword = "set-contact-tolerance")]
pub struct Puzzle2dConfigSetContactTolerance {
    pub value: f64,
}

/// 🎚️ Payload of [`Puzzle2dConfigMutation::SetBrushPlacementOverlapBudget`]; the record keeps the variant's wire fields byte-identical.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[dsl(keyword = "set-brush-placement-overlap-budget")]
pub struct Puzzle2dConfigSetBrushPlacementOverlapBudget {
    pub value: f64,
}

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum Puzzle2dConfigMutation {
    SetNodeKindWeights(Puzzle2dConfigSetNodeKindWeights),
    SetHandleKindWeights(Puzzle2dConfigSetHandleKindWeights),
    SetFillCount(Puzzle2dConfigSetFillCount),
    SetContactTolerance(Puzzle2dConfigSetContactTolerance),
    SetBrushPlacementOverlapBudget(Puzzle2dConfigSetBrushPlacementOverlapBudget),
}

impl protocol::Mutation<Puzzle2dConfig> for Puzzle2dConfigMutation {
    type Diff = Puzzle2dConfigDiff;

    fn may_emit_foreign_steps(&self) -> bool {
        false
    }

    const DESCRIPTORS: &'static [protocol::MutationLeafDescriptor] = &[
        protocol::MutationLeafDescriptor { schema_version: 1, owner: "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config", semantic_kind: "set-node-kind-weights", display_name: "Set Puzzle 2D Node Kind Weights", emoji: "🎚️", aggregate_variant: "SetNodeKindWeights", payload_schema: "puzzle.2dconfig", text_opcode: None, binary_tag: None, invertibility: protocol::MutationInvertibility::ExplicitMutation, diff_participation: protocol::MutationDiffParticipation::Detect, outcome_classes: &[protocol::MutationOutcomeClass::Applied], composition: protocol::MutationComposition::Atomic, required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema] },
        protocol::MutationLeafDescriptor { schema_version: 1, owner: "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config", semantic_kind: "set-handle-kind-weights", display_name: "Set Puzzle 2D Handle Kind Weights", emoji: "🎚️", aggregate_variant: "SetHandleKindWeights", payload_schema: "puzzle.2dconfig", text_opcode: None, binary_tag: None, invertibility: protocol::MutationInvertibility::ExplicitMutation, diff_participation: protocol::MutationDiffParticipation::Detect, outcome_classes: &[protocol::MutationOutcomeClass::Applied], composition: protocol::MutationComposition::Atomic, required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema] },
        protocol::MutationLeafDescriptor { schema_version: 1, owner: "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config", semantic_kind: "set-fill-count", display_name: "Set Puzzle 2D Fill Count", emoji: "🎚️", aggregate_variant: "SetFillCount", payload_schema: "puzzle.2dconfig", text_opcode: None, binary_tag: None, invertibility: protocol::MutationInvertibility::ExplicitMutation, diff_participation: protocol::MutationDiffParticipation::Detect, outcome_classes: &[protocol::MutationOutcomeClass::Applied], composition: protocol::MutationComposition::Atomic, required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema] },
        protocol::MutationLeafDescriptor { schema_version: 1, owner: "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config", semantic_kind: "set-contact-tolerance", display_name: "Set Puzzle 2D Contact Tolerance", emoji: "🎚️", aggregate_variant: "SetContactTolerance", payload_schema: "puzzle.2dconfig", text_opcode: None, binary_tag: None, invertibility: protocol::MutationInvertibility::ExplicitMutation, diff_participation: protocol::MutationDiffParticipation::Detect, outcome_classes: &[protocol::MutationOutcomeClass::Applied], composition: protocol::MutationComposition::Atomic, required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema] },
        protocol::MutationLeafDescriptor { schema_version: 1, owner: "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config", semantic_kind: "set-brush-placement-overlap-budget", display_name: "Set Puzzle 2D Brush Placement Overlap Budget", emoji: "🎚️", aggregate_variant: "SetBrushPlacementOverlapBudget", payload_schema: "puzzle.2dconfig", text_opcode: None, binary_tag: None, invertibility: protocol::MutationInvertibility::ExplicitMutation, diff_participation: protocol::MutationDiffParticipation::Detect, outcome_classes: &[protocol::MutationOutcomeClass::Applied], composition: protocol::MutationComposition::Atomic, required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema] },
    ];

    fn descriptor(&self) -> &'static protocol::MutationLeafDescriptor {
        match self {
            Self::SetNodeKindWeights(Puzzle2dConfigSetNodeKindWeights{ .. }) => &Self::DESCRIPTORS[0],
            Self::SetHandleKindWeights(Puzzle2dConfigSetHandleKindWeights{ .. }) => &Self::DESCRIPTORS[1],
            Self::SetFillCount(Puzzle2dConfigSetFillCount{ .. }) => &Self::DESCRIPTORS[2],
            Self::SetContactTolerance(Puzzle2dConfigSetContactTolerance{ .. }) => &Self::DESCRIPTORS[3],
            Self::SetBrushPlacementOverlapBudget(Puzzle2dConfigSetBrushPlacementOverlapBudget{ .. }) => &Self::DESCRIPTORS[4],
        }
    }




}

impl protocol::ColdMutation<Puzzle2dConfig> for Puzzle2dConfigMutation {
    type ReferenceDiff = Puzzle2dConfigDiff;
    fn diff(&self, base: &Puzzle2dConfig) -> protocol::MutationOutcome<Puzzle2dConfigDiff> {
        let diff = match self {
            Self::SetNodeKindWeights(payload) => Puzzle2dConfigDiff { node_kind_weights: Some(payload.to_map()).filter(|value| value != &base.node_kind_weights), ..Default::default() },
            Self::SetHandleKindWeights(payload) => Puzzle2dConfigDiff { handle_kind_weights: Some(payload.to_map()).filter(|value| value != &base.handle_kind_weights), ..Default::default() },
            Self::SetFillCount(Puzzle2dConfigSetFillCount{ value }) => Puzzle2dConfigDiff { fill_count: (value != &base.fill_count).then_some(*value), ..Default::default() },
            Self::SetContactTolerance(Puzzle2dConfigSetContactTolerance{ value }) => Puzzle2dConfigDiff { contact_tolerance: (value != &base.contact_tolerance).then_some(*value), ..Default::default() },
            Self::SetBrushPlacementOverlapBudget(Puzzle2dConfigSetBrushPlacementOverlapBudget{ value }) => Puzzle2dConfigDiff { brush_placement_overlap_budget: (value != &base.brush_placement_overlap_budget).then_some(*value), ..Default::default() },
        };
        if protocol::DiffAlgebra::<Puzzle2dConfig>::is_empty(&diff) {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", "The configuration already holds this value.");
        }
        protocol::MutationOutcome::new(diff)
    }
    fn inverse(&self, base: &Puzzle2dConfig) -> Result<Vec<Self>, semio_framework_value::ValueError> {
        Ok(vec![match self {
            Self::SetNodeKindWeights(Puzzle2dConfigSetNodeKindWeights{ .. }) => Self::SetNodeKindWeights(Puzzle2dConfigSetNodeKindWeights::from_map(&base.node_kind_weights)),
            Self::SetHandleKindWeights(Puzzle2dConfigSetHandleKindWeights{ .. }) => Self::SetHandleKindWeights(Puzzle2dConfigSetHandleKindWeights::from_map(&base.handle_kind_weights)),
            Self::SetFillCount(Puzzle2dConfigSetFillCount{ .. }) => Self::SetFillCount(Puzzle2dConfigSetFillCount{ value: base.fill_count }),
            Self::SetContactTolerance(Puzzle2dConfigSetContactTolerance{ .. }) => Self::SetContactTolerance(Puzzle2dConfigSetContactTolerance{ value: base.contact_tolerance }),
            Self::SetBrushPlacementOverlapBudget(Puzzle2dConfigSetBrushPlacementOverlapBudget{ .. }) => Self::SetBrushPlacementOverlapBudget(Puzzle2dConfigSetBrushPlacementOverlapBudget{ value: base.brush_placement_overlap_budget }),
        }])
    }
}

impl protocol::OpBinary for Puzzle2dConfigMutation {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        dsl::variants_binary::encode_op(self)
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        dsl::variants_binary::decode_op(bytes)
    }
}
semio_os_kernel::original_ordinal_operation_receiving!(Puzzle2dConfigMutation);

impl protocol::OpText for Puzzle2dConfigMutation {
    fn print_op(&self) -> String {
        semio_framework_pack_json::to_json_string(self)
    }
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        semio_framework_pack_json::from_json_str(line, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| semio_framework_diagnostic::TextError::from_value_error(error, semio_framework_diagnostic::TextSpan::at(1, 1)))
    }
}
//#endregion 🔖️ConfigMutation

//#region 🧪️Tests

//#endregion 🧪️Tests

pub const PUZZLE2D_LOD_MODE_AUTOMATIC: &str = "automatic";

/// 🎯️ The count a fresh 2d document offers: a batch large enough to be worth watching, small enough
/// that a first run finishes while the operator is still looking at it.
pub const PUZZLE2D_DEFAULT_FILL_COUNT: u32 = 100;

/// 🔭️ Zoom factor each triptych pane applies to the framed base zoom.
pub const PUZZLE2D_OVERVIEW_ZOOM_SCALE: f64 = 0.68;
pub const PUZZLE2D_DETAIL_ZOOM_SCALE: f64 = 2.15;
pub const PUZZLE2D_SELECTION_ZOOM_SCALE: f64 = 0.36;
