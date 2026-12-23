//! 🔲️ `Grid2dSnapshot` — the persisted WFC problem for a regular rectangular grid: the grid extent
//! and cell size, the periodicity of each axis, the TILE catalogue (each tile carrying its own 2D
//! media, drawn scaled into one cell), the directional ADJACENCY RULES between tile pairs, the
//! PINNED cells (hard pre-assignments) and the MASKED cells (holes the solve never fills). The
//! solved assignment is NEVER stored here — it is an inference over this spec
//! (`../💡️inferences/🦀️.rs`), exactly as `s.wfc.wfc2d`/`s.wfc.grid3d` do.

use ::semio_framework_schema::ArtifactSchema;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot;

//#region 🔖️Ids
pub const WFC_GRID2D_DOCUMENT_SCHEMA: &str = "s.wfc.grid2d";

/// 📏️ The largest extent either axis may take: 128×128 cells keep the solve's per-tick payload and the committed solve far below the 1 MiB retained-command and publication ceilings, so a larger grid is refused up front with a clear message instead of failing the commit.
pub const WFC_GRID2D_MAX_EXTENT: u32 = 128;
//#endregion 🔖️Ids

//#region 🔖️StdioKinds
/// 📥️ The stdio formats the grid2d document is read from.
pub const WFC_GRID2D_IMPORT_STDIO_KINDS: &[&str] = &["stdio.json", "stdio.txt"];
/// 📤️ The stdio formats the grid2d picture and document are written as.
pub const WFC_GRID2D_EXPORT_STDIO_KINDS: &[&str] = &["stdio.dwg", "stdio.dxf", "stdio.json", "stdio.pdf", "stdio.png", "stdio.svg", "stdio.txt"];
//#endregion 🔖️StdioKinds

//#region 🔖️Media
/// 🎨️ One 8-bit-per-channel colour — the single colour vocabulary every `wfc` artifact defines
/// locally (never imported across artifact crates: app-to-app coupling is audited and forbidden).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct WfcColor {
    pub r: u32,
    pub g: u32,
    pub b: u32,
    pub a: u32,
}

/// 📍️ One point in a tile's own `0..1` unit space — the tile is drawn scaled into the cell rect, so
/// media coordinates are resolution independent.
#[derive(Clone, Copy, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct WfcPoint2 {
    pub x: f64,
    pub y: f64,
}

/// ✏️ One SVG-flavoured path command (`M`/`L`/`Q`/`C`/`Z`), mirroring `🖍️draw`'s own `PathSegment`
/// vocabulary field-for-field WITHOUT depending on that crate — a deliberate local copy, since an
/// artifact crate may never import another app plugin's crate.
#[derive(Clone, Copy, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "camelCase")]
pub enum WfcPathSegment {
    MoveTo { to: WfcPoint2 },
    LineTo { to: WfcPoint2 },
    QuadTo { ctrl: WfcPoint2, to: WfcPoint2 },
    CubicTo { ctrl1: WfcPoint2, ctrl2: WfcPoint2, to: WfcPoint2 },
    Close,
}

/// 🖊️ One filled/stroked outline inside a vector tile.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct WfcVectorPath {
    #[value(default)]
    pub segments: Vec<WfcPathSegment>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<WfcColor>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub stroke: Option<WfcColor>,
    pub stroke_width: f64,
}

/// 🖼️ What one tile LOOKS like inside its cell: an inline indexed bitmap, an inline vector drawing,
/// or a composed `s.stdio.semio@v1/image` child. `Bitmap.pixels` is base64 of one palette index per
/// pixel, row-major — a compact, wire-safe carrier that keeps a 64×64 tile far under the retained
/// surface budget (`format: "base64"`, never `contentEncoding`: the owned JSON-Schema validator
/// refuses that keyword).
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "camelCase")]
pub enum WfcTileMedia2d {
    Bitmap { width: u32, height: u32, palette: Vec<WfcColor>, pixels: String },
    Vector { paths: Vec<WfcVectorPath> },
    Image { child: store::os_store::artifact_child::ArtifactChild<SemioImageSnapshot> },
}

impl Default for WfcTileMedia2d {
    fn default() -> Self {
        Self::Vector { paths: Vec::new() }
    }
}

/// 🪞️ The authored symmetry class of a tile.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "kebab-case")]
pub enum WfcTileSymmetry2d { #[default] None, X, I, Diagonal, T, L, F }

impl WfcTileSymmetry2d {
    pub const ALL: [Self; 7] = [Self::None, Self::X, Self::I, Self::Diagonal, Self::T, Self::L, Self::F];
    pub fn label(self) -> &'static str { match self { Self::None => "none", Self::X => "x", Self::I => "i", Self::Diagonal => "diagonal", Self::T => "t", Self::L => "l", Self::F => "f" } }
    pub fn parse(token: &str) -> Option<Self> { Self::ALL.into_iter().find(|class| class.label() == token) }
    pub fn is_none(&self) -> bool { *self == Self::None }

    pub fn preserves(self, transform: semio_s_plugin_wfc_engine::symmetry::Transform2d) -> bool {
        use semio_s_plugin_wfc_engine::symmetry::Transform2d::*;
        match self {
            Self::None | Self::F => matches!(transform, Identity),
            Self::X => true,
            Self::I => matches!(transform, Identity | Rot180 | FlipH | FlipV),
            Self::Diagonal => matches!(transform, Identity | Rot180 | FlipDiag | FlipAntiDiag),
            Self::T => matches!(transform, Identity | FlipH),
            Self::L => matches!(transform, Identity | FlipDiag),
        }
    }
}

/// 🀄️ One authored tile — the WFC pattern universe is exactly this list, in canonical id order.
/// `weight` is the sampling bias (`wfc_engine::weights::WeightTable` input); a non-positive weight
/// is refused by `create-tile`/`change-tile-weight`.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct WfcTile2d {
    pub id: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    pub weight: f64,
    #[value(default, skip_serializing_if = "WfcTileSymmetry2d::is_none")]
    pub symmetry: WfcTileSymmetry2d,
    pub media: WfcTileMedia2d,
}

/// 🧭️ Where tile B lies relative to tile A. `LEFT`/`RIGHT` are the `x` axis, `TOP`/`BOTTOM` the `y`
/// axis with `y` growing DOWNWARD (`TOP` = `y - 1`), matching the grid's row-major cell order.
/// 🔠️ The wire spelling is stated per variant, not through `rename_all`: the value derive supports
/// only `camelCase`/`kebab-case`/`lowercase`/`snake_case` and SILENTLY ignores anything else, which
/// would leave the wire on PascalCase while the JSON Schema and the GraphQL enum declare
/// `SCREAMING_SNAKE_CASE`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum WfcDirection2d {
    #[default]
    #[value(rename = "LEFT")]
    Left,
    #[value(rename = "RIGHT")]
    Right,
    #[value(rename = "TOP")]
    Top,
    #[value(rename = "BOTTOM")]
    Bottom,
}

impl WfcDirection2d {
    /// 🧭️ The `(dx, dy)` step this direction takes from A to B.
    pub fn offset(self) -> (i32, i32) {
        match self {
            Self::Left => (-1, 0),
            Self::Right => (1, 0),
            Self::Top => (0, -1),
            Self::Bottom => (0, 1),
        }
    }

    /// 🔁️ The direction that carries B back to A.
    pub fn opposite(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
            Self::Top => Self::Bottom,
            Self::Bottom => Self::Top,
        }
    }

    pub const ALL: [Self; 4] = [Self::Left, Self::Right, Self::Top, Self::Bottom];
}

/// 🔄️ Transforms a direction only when both tiles preserve the transformation.
pub fn symmetry_direction(a: WfcTileSymmetry2d, b: WfcTileSymmetry2d, direction: WfcDirection2d, transform: semio_s_plugin_wfc_engine::symmetry::Transform2d) -> Option<WfcDirection2d> {
    if !a.preserves(transform) || !b.preserves(transform) { return None }
    match transform.apply_offset(direction.offset()) {
        (-1, 0) => Some(WfcDirection2d::Left),
        (1, 0) => Some(WfcDirection2d::Right),
        (0, -1) => Some(WfcDirection2d::Top),
        (0, 1) => Some(WfcDirection2d::Bottom),
        _ => None,
    }
}

/// 🧭️ Visits each distinct transformed direction once, without an allocated set.
pub fn unique_symmetry_direction(a: WfcTileSymmetry2d, b: WfcTileSymmetry2d, direction: WfcDirection2d, index: usize) -> Option<WfcDirection2d> {
    let transforms = semio_s_plugin_wfc_engine::symmetry::Transform2d::ALL;
    let transformed = symmetry_direction(a, b, direction, *transforms.get(index)?)?;
    if transforms[..index].iter().any(|&prior| symmetry_direction(a, b, direction, prior) == Some(transformed)) { None } else { Some(transformed) }
}

/// 🧭️ An authored rule or earlier generated rule has priority over a derived candidate.
pub fn blocks_derived_rule(candidate: &WfcAdjacencyRule2d, direction: WfcDirection2d, source_index: usize, earlier: &WfcAdjacencyRule2d, earlier_index: usize, a: WfcTileSymmetry2d, b: WfcTileSymmetry2d) -> bool {
    if candidate.tile_a_id != earlier.tile_a_id || candidate.tile_b_id != earlier.tile_b_id { return false }
    if earlier.direction == direction { return true }
    earlier_index < source_index && semio_s_plugin_wfc_engine::symmetry::Transform2d::ALL.into_iter().any(|transform| symmetry_direction(a, b, earlier.direction, transform) == Some(direction))
}

/// ⛓️ One directional adjacency constraint: `allowed = true` permits tile B in `direction` of tile
/// A. **A pair with no rule for a direction defaults to `allowed = false`** — the rule set is the
/// complete whitelist, so an empty rule set collapses to an unsatisfiable problem the moment the
/// grid has two cells. `allowed = false` rows are authored so an editor can carry an explicit
/// refusal (and so a rule can be toggled without losing its id).
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct WfcAdjacencyRule2d {
    pub id: String,
    pub tile_a_id: String,
    pub tile_b_id: String,
    pub direction: WfcDirection2d,
    pub allowed: bool,
}

/// 📌️ A cell the author has pre-assigned — a hard pin the solve must respect.
#[derive(Clone, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct WfcPinnedCell2d {
    pub x: u32,
    pub y: u32,
    pub tile_id: String,
}

/// 🧺️ A cell the author narrowed to a set of candidate tiles (ascending, duplicate free); a pinned cell carries none.
#[derive(Clone, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct WfcRestrictedCell2d {
    pub x: u32,
    pub y: u32,
    pub tile_ids: Vec<String>,
}

/// 🖐️ The hand state one cell receives: its pin and allowed tiles (both empty leaves it free), and whether it is a hole; an absent `masked` leaves the mask as it is.
#[derive(Clone, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct WfcCellAssignment2d {
    pub x: u32,
    pub y: u32,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub pinned: Option<String>,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed: Vec<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub masked: Option<bool>,
}

/// 🕳️ A cell that is not part of the problem at all (a hole in the grid).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct WfcCell2d {
    pub x: u32,
    pub y: u32,
}
//#endregion 🔖️Media

//#region 🔖️Solver
/// 🎯️ Which unresolved cell the solver collapses next — the wire twin of the engine's `ObserveHeuristic`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, ToValue, FromValue, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "kebab-case")]
pub enum WfcHeuristic2d {
    #[default]
    WeightedEntropy,
    Mrv,
    Scanline,
}

impl WfcHeuristic2d {
    pub const ALL: [Self; 3] = [Self::WeightedEntropy, Self::Mrv, Self::Scanline];

    /// 🔤️ The wire token of this heuristic.
    pub fn label(self) -> &'static str {
        match self {
            Self::WeightedEntropy => "weighted-entropy",
            Self::Mrv => "mrv",
            Self::Scanline => "scanline",
        }
    }

    /// 🔤️ The heuristic a wire token names.
    pub fn parse(token: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|heuristic| heuristic.label() == token)
    }
}

/// 🎰️ Which restart schedule the solver follows once an attempt spends its backtrack budget.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, ToValue, FromValue, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "kebab-case")]
pub enum WfcRestartKind2d {
    #[default]
    Never,
    Fixed,
    Geometric,
    Luby,
}

impl WfcRestartKind2d {
    pub const ALL: [Self; 4] = [Self::Never, Self::Fixed, Self::Geometric, Self::Luby];

    /// 🔤️ The wire token of this restart kind.
    pub fn label(self) -> &'static str {
        match self {
            Self::Never => "never",
            Self::Fixed => "fixed",
            Self::Geometric => "geometric",
            Self::Luby => "luby",
        }
    }

    /// 🔤️ The restart kind a wire token names.
    pub fn parse(token: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.label() == token)
    }
}

/// 🎰️ The restart schedule: `never` carries neither `base` nor `factor`; `fixed` and `luby` carry a `base >= 1` and no `factor`; `geometric` carries a `base >= 1` and a finite `factor > 1`.
#[derive(Clone, Copy, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct WfcRestart2d {
    pub kind: WfcRestartKind2d,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<u64>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub factor: Option<f64>,
}

/// ⚙️ The persisted solver settings of this document — authored only via `change-solver`, never ambient, so the solve inference's `DepHash` caching stays sound. The default reproduces the engine's `WfcJobConfig::default()`: weighted entropy, unlimited backtracks, no restarts, one attempt.
#[derive(Clone, Copy, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct WfcSolver2d {
    pub heuristic: WfcHeuristic2d,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub max_backtracks: Option<u64>,
    pub restart: WfcRestart2d,
    pub max_attempts: u32,
}

impl Default for WfcSolver2d {
    fn default() -> Self {
        Self { heuristic: WfcHeuristic2d::WeightedEntropy, max_backtracks: None, restart: WfcRestart2d::default(), max_attempts: 1 }
    }
}

impl WfcSolver2d {
    /// 🛡️ Why these settings are refused, `None` when they are admissible.
    pub fn refusal(&self) -> Option<&'static str> {
        if self.max_attempts == 0 {
            return Some("grid2d-solver-max-attempts-below-one");
        }
        let WfcRestart2d { kind, base, factor } = self.restart;
        match kind {
            WfcRestartKind2d::Never if base.is_some() || factor.is_some() => Some("grid2d-solver-restart-never-takes-no-parameters"),
            WfcRestartKind2d::Fixed | WfcRestartKind2d::Luby if base.is_none_or(|base| base == 0) || factor.is_some() => Some("grid2d-solver-restart-needs-base-at-least-one-and-no-factor"),
            WfcRestartKind2d::Geometric if base.is_none_or(|base| base == 0) || factor.is_none_or(|factor| !factor.is_finite() || factor <= 1.0) => Some("grid2d-solver-restart-geometric-needs-base-at-least-one-and-factor-above-one"),
            _ => None,
        }
    }

    /// 🔌️ The ONE mapping from these settings to the engine's job configuration — host inference and interactive fill both read it, so a cached solve equals the interactive preview. Out-of-range values are clamped like every reader of this document (`attempts >= 1`, `base >= 1`, `factor > 1`).
    pub fn job_config(&self) -> semio_s_plugin_wfc_engine::job::WfcJobConfig {
        use semio_s_plugin_wfc_engine::job::{ObserveHeuristic, RestartSchedule, WfcJobConfig};
        let base = self.restart.base.unwrap_or(1).max(1);
        let factor = self.restart.factor.filter(|factor| factor.is_finite() && *factor > 1.0).unwrap_or(2.0);
        WfcJobConfig {
            heuristic: match self.heuristic {
                WfcHeuristic2d::WeightedEntropy => ObserveHeuristic::WeightedEntropy,
                WfcHeuristic2d::Mrv => ObserveHeuristic::Mrv,
                WfcHeuristic2d::Scanline => ObserveHeuristic::Scanline,
            },
            max_backtracks: self.max_backtracks,
            restart: match self.restart.kind {
                WfcRestartKind2d::Never => RestartSchedule::Never,
                WfcRestartKind2d::Fixed => RestartSchedule::Fixed(base),
                WfcRestartKind2d::Geometric => RestartSchedule::Geometric { base, factor },
                WfcRestartKind2d::Luby => RestartSchedule::Luby(base),
            },
            max_attempts: self.max_attempts.max(1),
            ..WfcJobConfig::default()
        }
    }
}
//#endregion 🔖️Solver

//#region 🔖️Snapshot
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, ArtifactSchema, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase")]
#[artifact_schema(id = "s.wfc.grid2d")]
pub struct Grid2dSnapshot {
    #[state(artifact)]
    pub schema: String,
    /// 🎲 Deterministic solve seed — PERSISTED, authored only via `change-seed`, never ambient, so
    /// the solve inference's `DepHash` caching stays sound.
    #[state(artifact)]
    pub seed: u64,
    #[state(artifact)]
    pub solver: WfcSolver2d,
    #[state(artifact)]
    pub width: u32,
    #[state(artifact)]
    pub height: u32,
    #[state(artifact)]
    pub cell_width: f64,
    #[state(artifact)]
    pub cell_height: f64,
    #[state(artifact)]
    pub periodic_x: bool,
    #[state(artifact)]
    pub periodic_y: bool,
    #[state(artifact)]
    #[value(default)]
    pub tiles: Vec<WfcTile2d>,
    #[state(artifact)]
    #[value(default)]
    pub rules: Vec<WfcAdjacencyRule2d>,
    #[state(artifact)]
    #[value(default)]
    pub pinned: Vec<WfcPinnedCell2d>,
    #[state(artifact)]
    #[value(default)]
    pub masked: Vec<WfcCell2d>,
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub restricted: Vec<WfcRestrictedCell2d>,
}

impl Default for Grid2dSnapshot {
    fn default() -> Self {
        Self {
            schema: WFC_GRID2D_DOCUMENT_SCHEMA.into(),
            seed: 0,
            solver: WfcSolver2d::default(),
            width: 1,
            height: 1,
            cell_width: 1.0,
            cell_height: 1.0,
            periodic_x: false,
            periodic_y: false,
            tiles: Vec::new(),
            rules: Vec::new(),
            pinned: Vec::new(),
            masked: Vec::new(),
            restricted: Vec::new(),
        }
    }
}

impl Grid2dSnapshot {
    /// 🪞️ Expands rules by transformations that preserve both authored tiles, retaining explicit rules.
    pub fn with_derived_rules(mut self) -> Self {
        use semio_s_plugin_wfc_engine::symmetry::Transform2d;
        let authored = self.rules.clone();
        for rule in authored {
            let Some(a) = self.tiles.iter().find(|tile| tile.id == rule.tile_a_id) else { continue };
            let Some(b) = self.tiles.iter().find(|tile| tile.id == rule.tile_b_id) else { continue };
            for transform in Transform2d::ALL {
                let Some(direction) = symmetry_direction(a.symmetry, b.symmetry, rule.direction, transform) else { continue };
                if self.rules.iter().any(|entry| entry.tile_a_id == rule.tile_a_id && entry.tile_b_id == rule.tile_b_id && entry.direction == direction) { continue }
                let mut id = format!("{}-symmetry-{direction:?}", rule.id);
                while self.rules.iter().any(|entry| entry.id == id) { id.push('_'); }
                self.rules.push(WfcAdjacencyRule2d { id, direction, ..rule.clone() });
            }
        }
        self
    }
}
//#endregion 🔖️Snapshot

//#region 🔖️Addressing
/// 🔑️ The canonical sort key of a pinned/masked cell — row-major, so a cell list is always ordered
/// exactly the way the grid itself is walked.
pub fn cell_key(x: u32, y: u32) -> (u32, u32) {
    (y, x)
}

pub fn tile_index(snapshot: &Grid2dSnapshot, id: &str) -> Option<usize> {
    snapshot.tiles.iter().position(|tile| tile.id == id)
}

pub fn rule_index(snapshot: &Grid2dSnapshot, id: &str) -> Option<usize> {
    snapshot.rules.iter().position(|rule| rule.id == id)
}

pub fn pinned_index(snapshot: &Grid2dSnapshot, x: u32, y: u32) -> Option<usize> {
    snapshot.pinned.iter().position(|cell| cell.x == x && cell.y == y)
}

pub fn masked_index(snapshot: &Grid2dSnapshot, x: u32, y: u32) -> Option<usize> {
    snapshot.masked.iter().position(|cell| cell.x == x && cell.y == y)
}

pub fn restricted_index(snapshot: &Grid2dSnapshot, x: u32, y: u32) -> Option<usize> {
    snapshot.restricted.iter().position(|cell| cell.x == x && cell.y == y)
}

/// 🧭️ Whether `(x, y)` is inside the authored grid extent.
pub fn in_bounds(snapshot: &Grid2dSnapshot, x: u32, y: u32) -> bool {
    x < snapshot.width && y < snapshot.height
}

/// 📐️ The world rect one cell occupies, at the authored cell size.
pub fn cell_rect(snapshot: &Grid2dSnapshot, x: u32, y: u32) -> (f64, f64, f64, f64) {
    (f64::from(x) * snapshot.cell_width, f64::from(y) * snapshot.cell_height, snapshot.cell_width, snapshot.cell_height)
}
//#endregion 🔖️Addressing

//#region 🔖️PaletteStream




//#endregion 🔖️PaletteStream

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests




/// 🔑️ The identity of a `WfcTile2d` inside its list delta.
impl semio_os_kernel::list_delta::Keyed for WfcTile2d {
    type Key = String;
    fn key(&self) -> String {
        self.id.clone()
    }
}

/// 🔑️ The identity of a `WfcAdjacencyRule2d` inside its list delta.
impl semio_os_kernel::list_delta::Keyed for WfcAdjacencyRule2d {
    type Key = String;
    fn key(&self) -> String {
        self.id.clone()
    }
}

/// 🔑️ The identity of a `WfcPinnedCell2d` inside its list delta.
impl semio_os_kernel::list_delta::Keyed for WfcPinnedCell2d {
    type Key = String;
    fn key(&self) -> String {
        format!("{},{}", self.x, self.y)
    }
}

/// 🔑️ The identity of a `WfcRestrictedCell2d` inside its list delta.
impl semio_os_kernel::list_delta::Keyed for WfcRestrictedCell2d {
    type Key = String;
    fn key(&self) -> String {
        format!("{},{}", self.x, self.y)
    }
}

/// 🔑️ The identity of a `WfcCell2d` inside its list delta.
impl semio_os_kernel::list_delta::Keyed for WfcCell2d {
    type Key = String;
    fn key(&self) -> String {
        format!("{},{}", self.x, self.y)
    }
}
