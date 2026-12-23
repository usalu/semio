//! 🧱️ `Grid3dSnapshot` — the persisted WFC problem for a regular, NON-UNIFORM box grid: the grid
//! extent (`width`/`height`/`depth`) with one explicit size per column, row and layer
//! (`cellSizesX`/`cellSizesY`/`cellSizesZ`), the per-axis periodicity flags, the TILE catalogue
//! (mesh media, inline or as a composed `s.stdio.semio@v1/mesh` child), the directed six-neighbour
//! ADJACENCY RULES between tiles, the user PINS and the MASKED cells.
//!
//! 🚫️ The SOLVE is never stored here: it is an inference (`../💡️inferences/🦀️.rs`) over this spec,
//! exactly as the sibling wfc artifacts state it — only the PROBLEM is authored, the SOLUTION is
//! derived and republished into the preview window, never mutation-authored persisted state.

use ::semio_framework_schema::ArtifactSchema;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot;

//#region 🔖️Ids
pub const WFC_GRID3D_DOCUMENT_SCHEMA: &str = "s.wfc.grid3d";
/// 📥️ The stdio kinds a `grid3d` document is read from.
pub const WFC_GRID3D_IMPORT_STDIO_KINDS: &[&str] = &["stdio.json", "stdio.txt"];
/// 📤️ The stdio kinds a `grid3d` document is written as.
pub const WFC_GRID3D_EXPORT_STDIO_KINDS: &[&str] = &["stdio.gltf", "stdio.json", "stdio.obj", "stdio.ply", "stdio.png", "stdio.stl", "stdio.txt"];
//#endregion 🔖️Ids

//#region 🔖️Color
/// 🎨️ Straight-alpha RGBA, every channel `0..=255`. Values outside that range are clamped by every
/// reader rather than refused, so a hand-authored document never fails to render.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Grid3dColor {
    pub r: u32,
    pub g: u32,
    pub b: u32,
    pub a: u32,
}
//#endregion 🔖️Color

//#region 🔖️Media
/// 🔺️ Inline triangle geometry in the TILE-SPACE unit box `0..1` on every axis — the renderer scales
/// it into whatever box the cell it lands in actually occupies, so one tile mesh serves every cell
/// size on a non-uniform grid. `positions` is xyz triples, `indices` is triangle corners.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Grid3dMesh {
    #[value(default)]
    pub positions: Vec<f64>,
    #[value(default)]
    pub indices: Vec<u32>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<Grid3dColor>,
}

/// 🗿️ A tile's 3D media: either geometry authored INLINE in this document, or a handle to a composed
/// `s.stdio.semio@v1/mesh` child the host hydrates. A handle whose child is not hydrated renders as
/// a unit-box placeholder rather than failing the surface (the raster/remodel "fail soft" rule).
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "camelCase")]
pub enum Grid3dTileMedia {
    Mesh { mesh: Grid3dMesh },
    MeshChild { child: store::os_store::artifact_child::ArtifactChild<SemioMeshSnapshot> },
}

impl Default for Grid3dTileMedia {
    fn default() -> Self {
        Grid3dTileMedia::Mesh { mesh: Grid3dMesh::default() }
    }
}

/// 🌉️ Hand `dsl::DslField` impl — `Grid3dTileMedia` is a `DslEnum` (`DslVariants` only) and
/// `Grid3dTile::media` is a REQUIRED, never-optional field that must stay a bare `Grid3dTileMedia`
/// (`s.process.process3d`'s `MeasureRecipe` precedent).
impl semio_framework_dsl_record::BorrowedDslField for Grid3dTileMedia {
    const SHAPE: semio_framework_dsl_record::BorrowedShape = semio_framework_dsl_record::BorrowedShape::Statements(<Self as semio_framework_dsl_record::BorrowedDslVariants>::VARIANTS);
}

impl semio_framework_dsl_record::DslField for Grid3dTileMedia {
    fn shape() -> semio_framework_dsl_record::Shape {
        semio_framework_dsl_record::Shape::Statements(<Grid3dTileMedia as semio_framework_dsl_record::DslVariants>::variants())
    }
    fn to_value(&self) -> semio_framework_dsl_record::FieldValue {
        semio_framework_dsl_record::FieldValue::Statements(vec![<Grid3dTileMedia as semio_framework_dsl_record::DslVariants>::to_named_record(self)])
    }
    fn from_value(value: &semio_framework_dsl_record::FieldValue) -> Result<Self, String> {
        match value {
            semio_framework_dsl_record::FieldValue::Statements(items) if items.len() == 1 => <Grid3dTileMedia as semio_framework_dsl_record::DslVariants>::from_named_record(&items[0].0, &items[0].1).map_err(|error| error.message),
            other => Err(format!("expected exactly 1 tagged tile media value, found {other:?} / genau 1 gekennzeichneter Medienwert der Kachel erwartet, gefunden {other:?}")),
        }
    }
fn shape_controlled<C:semio_framework_dsl_record::NativeSchemaControl>(control:&mut C)->Result<semio_framework_dsl_record::Shape,semio_framework_value::ValueError>{Ok(semio_framework_dsl_record::Shape::Statements(<Self as semio_framework_dsl_record::DslVariants>::variants_controlled(control)?))}
fn from_value_controlled(value:&semio_framework_dsl_record::FieldValue,control:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>)->Result<Self,semio_framework_value::ValueError>{match value{semio_framework_dsl_record::FieldValue::Statements(items)if items.len()==1=><Self as semio_framework_dsl_record::DslVariants>::from_named_record_controlled(&items[0].0,&items[0].1,control),_=>Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue,"grid3d expected exactly one tagged media record / grid3d erwartet genau einen gekennzeichneten Mediendatensatz"))}}
fn to_value_controlled(&self,control:&mut semio_framework_value::NativeEncodeControl<'_>)->Result<semio_framework_dsl_record::FieldValue,semio_framework_value::ValueError>{semio_framework_dsl_record::native_encoding::project_statements(std::slice::from_ref(self),control)}
fn retire_decoded(self){<Self as semio_framework_dsl_record::DslVariants>::retire_decoded_variant(self)}

}

/// 🗿️ One placeable tile — the WFC pattern universe of this document. `weight` is the selection
/// bias the solver samples with; every mutation refuses a non-positive or non-finite weight.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Grid3dTile {
    pub id: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    pub weight: f64,
    #[dsl(statements, block)]
    pub media: Grid3dTileMedia,
}
//#endregion 🔖️Media

//#region 🔖️Rule
/// 🧭️ Which of the six face neighbours a rule speaks about: `B lies in <direction> of A`.
/// `LEFT`/`RIGHT` is −x/+x, `BOTTOM`/`TOP` is −y/+y, `FRONT`/`BACK` is −z/+z.
///
/// 🔤️ The tokens are spelled PER VARIANT, not through `rename_all`: `semio_framework_value_derive`
/// accepts only `camelCase`/`kebab-case`/`lowercase`/`snake_case` there and silently ignores any
/// other spelling, which would leave the wire on `Left`/`Right` while every schema leaf declares
/// `LEFT`/`RIGHT` (measured on the sibling `s.wfc.grid2d`, ticket 26/09/18/EXTRACT-WFC-PLUGIN).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, ToValue, FromValue, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum Grid3dDirection {
    #[value(rename = "LEFT")]
    Left,
    #[default]
    #[value(rename = "RIGHT")]
    Right,
    #[value(rename = "FRONT")]
    Front,
    #[value(rename = "BACK")]
    Back,
    #[value(rename = "BOTTOM")]
    Bottom,
    #[value(rename = "TOP")]
    Top,
}

impl Grid3dDirection {
    /// 🧭️ The six directions in the order the stencil relations are declared in.
    pub const ALL: [Grid3dDirection; 6] = [Grid3dDirection::Right, Grid3dDirection::Left, Grid3dDirection::Top, Grid3dDirection::Bottom, Grid3dDirection::Back, Grid3dDirection::Front];

    /// 🧭️ Index into `Stencil3d::Face6`'s own offset order `[+x, −x, +y, −y, +z, −z]`.
    pub fn stencil_index(self) -> usize {
        match self {
            Grid3dDirection::Right => 0,
            Grid3dDirection::Left => 1,
            Grid3dDirection::Top => 2,
            Grid3dDirection::Bottom => 3,
            Grid3dDirection::Back => 4,
            Grid3dDirection::Front => 5,
        }
    }

    pub fn opposite(self) -> Grid3dDirection {
        match self {
            Grid3dDirection::Left => Grid3dDirection::Right,
            Grid3dDirection::Right => Grid3dDirection::Left,
            Grid3dDirection::Front => Grid3dDirection::Back,
            Grid3dDirection::Back => Grid3dDirection::Front,
            Grid3dDirection::Bottom => Grid3dDirection::Top,
            Grid3dDirection::Top => Grid3dDirection::Bottom,
        }
    }

    /// 🔤️ The wire token this direction carries — the ONE spelling every schema leaf, fixture and
    /// oracle declares.
    pub fn label(self) -> &'static str {
        match self {
            Grid3dDirection::Left => "LEFT",
            Grid3dDirection::Right => "RIGHT",
            Grid3dDirection::Front => "FRONT",
            Grid3dDirection::Back => "BACK",
            Grid3dDirection::Bottom => "BOTTOM",
            Grid3dDirection::Top => "TOP",
        }
    }
}

/// 📏️ Which per-axis size array a `change-cell-sizes` mutation addresses.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, ToValue, FromValue, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub enum Grid3dAxis {
    #[default]
    X,
    Y,
    Z,
}

impl Grid3dAxis {
    /// 📏️ The extent this axis' size array must match.
    pub fn extent(self, snapshot: &Grid3dSnapshot) -> u32 {
        match self {
            Grid3dAxis::X => snapshot.width,
            Grid3dAxis::Y => snapshot.height,
            Grid3dAxis::Z => snapshot.depth,
        }
    }

    /// 📏️ This axis' current size array.
    pub fn sizes(self, snapshot: &Grid3dSnapshot) -> &Vec<f64> {
        match self {
            Grid3dAxis::X => &snapshot.cell_sizes_x,
            Grid3dAxis::Y => &snapshot.cell_sizes_y,
            Grid3dAxis::Z => &snapshot.cell_sizes_z,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Grid3dAxis::X => "x",
            Grid3dAxis::Y => "y",
            Grid3dAxis::Z => "z",
        }
    }
}

/// ⛓️ One directed adjacency rule. `allowed = true` admits `B` in `direction` of `A` (and, by the
/// stencil's declared inverse, `A` in the opposite direction of `B`); `allowed = false` DENIES the
/// pair outright, and a deny always wins over any allow. A tile pair no rule mentions for a
/// direction is NOT allowed — the rule set is a closed allow-list, never a deny-list.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Grid3dRule {
    pub id: String,
    pub tile_a_id: String,
    pub tile_b_id: String,
    pub direction: Grid3dDirection,
    pub allowed: bool,
}
//#endregion 🔖️Rule

//#region 🔖️Cells
/// 📌️ A hard pre-assignment the solver must respect — a domain restriction feeding the solve, never
/// overwritten by it.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Grid3dPinnedCell {
    pub x: u32,
    pub y: u32,
    pub z: u32,
    pub tile_id: String,
}

/// 🚫️ A cell excluded from the topology entirely — it gets no arcs and is never assigned, which is
/// how a non-box shape is carved out of the regular grid.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Grid3dCell {
    pub x: u32,
    pub y: u32,
    pub z: u32,
}
/// 🎚️ A partial collapse the solver must respect: the cell may only take one of `tile_ids`. A masked cell carries neither pin nor restriction; a pinned cell's restriction allows its tile.
#[derive(Clone, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Grid3dRestrictedCell {
    pub x: u32,
    pub y: u32,
    pub z: u32,
    pub tile_ids: Vec<String>,
}
//#endregion 🔖️Cells

/// 🎯️ The order in which the solver selects an unresolved cell.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "kebab-case")]
pub enum Grid3dHeuristic {
    #[default]
    WeightedEntropy,
    Mrv,
    Scanline,
}

impl Grid3dHeuristic {
    pub const ALL: [Self; 3] = [Self::WeightedEntropy, Self::Mrv, Self::Scanline];
    pub fn label(self) -> &'static str { match self { Self::WeightedEntropy => "weighted-entropy", Self::Mrv => "mrv", Self::Scanline => "scanline" } }
    pub fn parse(value: &str) -> Option<Self> { Self::ALL.into_iter().find(|item| item.label() == value) }
}

/// 🎰️ The restart schedule used after a failed attempt.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "kebab-case")]
pub enum Grid3dRestartKind {
    #[default]
    Never,
    Fixed,
    Geometric,
    Luby,
}

impl Grid3dRestartKind {
    pub const ALL: [Self; 4] = [Self::Never, Self::Fixed, Self::Geometric, Self::Luby];
    pub fn label(self) -> &'static str { match self { Self::Never => "never", Self::Fixed => "fixed", Self::Geometric => "geometric", Self::Luby => "luby" } }
    pub fn parse(value: &str) -> Option<Self> { Self::ALL.into_iter().find(|item| item.label() == value) }
}

/// 🔁️ The parameters of the restart schedule.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Grid3dRestart {
    pub kind: Grid3dRestartKind,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<u64>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub factor: Option<f64>,
}

/// ⚙️ Persisted settings used to solve the grid.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Grid3dSolver {
    pub heuristic: Grid3dHeuristic,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub max_backtracks: Option<u64>,
    pub restart: Grid3dRestart,
    pub max_attempts: u32,
}

impl Default for Grid3dSolver {
    fn default() -> Self { Self { heuristic: Grid3dHeuristic::WeightedEntropy, max_backtracks: None, restart: Grid3dRestart::default(), max_attempts: 1 } }
}

impl Grid3dSolver {
    pub fn refusal(&self) -> Option<&'static str> {
        if self.max_attempts == 0 { return Some("grid3d-solver-max-attempts-below-one"); }
        match (self.restart.kind, self.restart.base, self.restart.factor) {
            (Grid3dRestartKind::Never, None, None) => None,
            (Grid3dRestartKind::Fixed | Grid3dRestartKind::Luby, Some(base), None) if base > 0 => None,
            (Grid3dRestartKind::Geometric, Some(base), Some(factor)) if base > 0 && factor.is_finite() && factor > 1.0 => None,
            (Grid3dRestartKind::Never, _, _) => Some("grid3d-solver-restart-never-takes-no-parameters"),
            (Grid3dRestartKind::Fixed | Grid3dRestartKind::Luby, _, _) => Some("grid3d-solver-restart-needs-base-at-least-one-and-no-factor"),
            _ => Some("grid3d-solver-restart-geometric-needs-base-at-least-one-and-factor-above-one"),
        }
    }

    /// 🔌️ Maps persisted settings to the solver's job configuration.
    pub fn job_config(&self) -> semio_s_plugin_wfc_engine::job::WfcJobConfig {
        use semio_s_plugin_wfc_engine::job::{ObserveHeuristic, RestartSchedule, WfcJobConfig};
        let base = self.restart.base.unwrap_or(1).max(1);
        let factor = self.restart.factor.filter(|factor| factor.is_finite() && *factor > 1.0).unwrap_or(2.0);
        WfcJobConfig {
            heuristic: match self.heuristic { Grid3dHeuristic::WeightedEntropy => ObserveHeuristic::WeightedEntropy, Grid3dHeuristic::Mrv => ObserveHeuristic::Mrv, Grid3dHeuristic::Scanline => ObserveHeuristic::Scanline },
            max_backtracks: self.max_backtracks,
            restart: match self.restart.kind { Grid3dRestartKind::Never => RestartSchedule::Never, Grid3dRestartKind::Fixed => RestartSchedule::Fixed(base), Grid3dRestartKind::Geometric => RestartSchedule::Geometric { base, factor }, Grid3dRestartKind::Luby => RestartSchedule::Luby(base) },
            max_attempts: self.max_attempts.max(1),
            ..WfcJobConfig::default()
        }
    }
}

//#region 🔖️Snapshot
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, ArtifactSchema, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase")]
#[dsl(id = "wfc.grid3d", layout = "lines")]
#[artifact_schema(id = "s.wfc.grid3d")]
pub struct Grid3dSnapshot {
    #[state(artifact)]
    pub schema: String,
    /// 🎲️ Deterministic solve seed — PERSISTED, authored only via `change-seed`, never ambient: the
    /// solve inference's `DepHash` caching is sound only when `compute` is a pure function of
    /// snapshot content, seed included.
    #[state(artifact)]
    pub seed: u64,
    #[state(artifact)]
    pub width: u32,
    #[state(artifact)]
    pub height: u32,
    #[state(artifact)]
    pub depth: u32,
    /// 📏️ One size per column/row/layer — `cellSizesX.len() == width` and so on is an invariant every
    /// mutation upholds, so cell `n`'s world extent is the cumulative sum of the sizes before it.
    #[state(artifact)]
    #[value(default)]
    pub cell_sizes_x: Vec<f64>,
    #[state(artifact)]
    #[value(default)]
    pub cell_sizes_y: Vec<f64>,
    #[state(artifact)]
    #[value(default)]
    pub cell_sizes_z: Vec<f64>,
    #[state(artifact)]
    pub periodic_x: bool,
    #[state(artifact)]
    pub periodic_y: bool,
    #[state(artifact)]
    pub periodic_z: bool,
    #[state(artifact)]
    #[value(default)]
    #[dsl(table)]
    pub tiles: Vec<Grid3dTile>,
    #[state(artifact)]
    #[value(default)]
    #[dsl(table)]
    pub rules: Vec<Grid3dRule>,
    #[state(artifact)]
    #[value(default)]
    #[dsl(table)]
    pub pinned: Vec<Grid3dPinnedCell>,
    #[state(artifact)]
    #[value(default)]
    #[dsl(table)]
    pub masked: Vec<Grid3dCell>,
    #[state(artifact)]
    #[value(default)]
    #[dsl(table)]
    pub restricted: Vec<Grid3dRestrictedCell>,
    #[state(artifact)]
    pub solver: Grid3dSolver,
}

impl Default for Grid3dSnapshot {
    fn default() -> Self {
        Self {
            schema: WFC_GRID3D_DOCUMENT_SCHEMA.into(),
            seed: 0,
            width: 1,
            height: 1,
            depth: 1,
            cell_sizes_x: vec![1.0],
            cell_sizes_y: vec![1.0],
            cell_sizes_z: vec![1.0],
            periodic_x: false,
            periodic_y: false,
            periodic_z: false,
            tiles: Vec::new(),
            rules: Vec::new(),
            pinned: Vec::new(),
            masked: Vec::new(),
            restricted: Vec::new(),
            solver: Grid3dSolver::default(),
        }
    }
}
//#endregion 🔖️Snapshot

//#region 🔖️HandcraftedArtifactCodecs



//#endregion 🔖️HandcraftedArtifactCodecs

//#region 🔖️Limits
/// 🛑️ The most tiles a document may hold — the solver's admission bound, enforced at edit time so no authored document is ever too large to solve.
pub const MAX_GRID3D_TILES: usize = 4_096;
/// 🛑️ The most adjacency rules a document may hold.
pub const MAX_GRID3D_RULES: usize = 262_144;
/// 🛑️ The most cells (`width × height × depth`) a grid may hold; one axis alone may reach it, the product may not.
pub const MAX_GRID3D_CELLS: usize = 262_144;

/// 🔢️ `width × height × depth` without overflow.
pub fn cell_count(width: u32, height: u32, depth: u32) -> u64 {
    u64::from(width) * u64::from(height) * u64::from(depth)
}
//#endregion 🔖️Limits

//#region 🔖️Addressing
/// 📐️ The canonical sort key of one pinned/masked cell — the ordering every collection mutation
/// inserts at, so a delete and its inverse create round-trip at the SAME index.
pub fn cell_key(x: u32, y: u32, z: u32) -> String {
    format!("{x}:{y}:{z}")
}

pub fn tile_index(snapshot: &Grid3dSnapshot, id: &str) -> Option<usize> {
    snapshot.tiles.iter().position(|tile| tile.id == id)
}

pub fn rule_index(snapshot: &Grid3dSnapshot, id: &str) -> Option<usize> {
    snapshot.rules.iter().position(|rule| rule.id == id)
}

pub fn pinned_index(snapshot: &Grid3dSnapshot, x: u32, y: u32, z: u32) -> Option<usize> {
    snapshot.pinned.iter().position(|cell| (cell.x, cell.y, cell.z) == (x, y, z))
}

pub fn masked_index(snapshot: &Grid3dSnapshot, x: u32, y: u32, z: u32) -> Option<usize> {
    snapshot.masked.iter().position(|cell| (cell.x, cell.y, cell.z) == (x, y, z))
}

pub fn restricted_index(snapshot: &Grid3dSnapshot, x: u32, y: u32, z: u32) -> Option<usize> {
    snapshot.restricted.iter().position(|cell| (cell.x, cell.y, cell.z) == (x, y, z))
}

/// 📐️ Cell `index`'s lower world coordinate on one axis — the cumulative sum of every size before
/// it, which is what makes the grid non-uniform without any framework-level grid helper.
pub fn axis_offset(sizes: &[f64], index: usize) -> f64 {
    sizes.iter().take(index).sum()
}

/// 📐️ Cell `index`'s own size on one axis, defaulting to `1.0` for an index the array does not
/// reach (a document authored short).
pub fn axis_size(sizes: &[f64], index: usize) -> f64 {
    sizes.get(index).copied().filter(|size| size.is_finite() && *size > 0.0).unwrap_or(1.0)
}

/// 📐️ Whether a cell coordinate is inside the declared grid extent.
pub fn cell_in_grid(snapshot: &Grid3dSnapshot, x: u32, y: u32, z: u32) -> bool {
    x < snapshot.width && y < snapshot.height && z < snapshot.depth
}

/// 📏️ One axis' size array resized to `extent`: truncated, or extended with the last authored size
/// (`1.0` when there is none). The one place `resize-grid` derives the new arrays from.
pub fn resized_axis(sizes: &[f64], extent: u32) -> Vec<f64> {
    let extent = extent as usize;
    let fill = sizes.last().copied().filter(|size| size.is_finite() && *size > 0.0).unwrap_or(1.0);
    let mut next: Vec<f64> = sizes.iter().take(extent).copied().collect();
    while next.len() < extent {
        next.push(fill);
    }
    next
}
//#endregion 🔖️Addressing

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

//#region 🚚️Carrier
/// 🚚️ The carrier this facet's text form speaks, named as the schema names the export.
pub type Grid3dSnapshotText = String;
//#endregion 🚚️Carrier






/// 🔑️ The identity of a `Grid3dTile` inside its list delta.
impl semio_os_kernel::list_delta::Keyed for Grid3dTile {
    type Key = String;
    fn key(&self) -> String {
        self.id.clone()
    }
}

/// 🔑️ The identity of a `Grid3dRule` inside its list delta.
impl semio_os_kernel::list_delta::Keyed for Grid3dRule {
    type Key = String;
    fn key(&self) -> String {
        self.id.clone()
    }
}

/// 🔑️ The identity of a `Grid3dPinnedCell` inside its list delta.
impl semio_os_kernel::list_delta::Keyed for Grid3dPinnedCell {
    type Key = String;
    fn key(&self) -> String {
        cell_key(self.x, self.y, self.z)
    }
}

/// 🔑️ The identity of a `Grid3dCell` inside its list delta.
impl semio_os_kernel::list_delta::Keyed for Grid3dCell {
    type Key = String;
    fn key(&self) -> String {
        cell_key(self.x, self.y, self.z)
    }
}

/// 🔑️ The identity of a `Grid3dRestrictedCell` inside its list delta.
impl semio_os_kernel::list_delta::Keyed for Grid3dRestrictedCell {
    type Key = String;
    fn key(&self) -> String {
        cell_key(self.x, self.y, self.z)
    }
}
