//! 🌊️ `Wfc2dSnapshot` — the persisted WFC problem for an ARBITRARY 2D slot graph: SLOTS (rectangles
//! at free `x`/`y` with a `width`/`height`, the solver's variables), EDGES (the explicit adjacency
//! graph propagation runs over — no grid stencil is assumed, and each edge names a RELATION class),
//! TILES (the placeable alphabet, each carrying its own inline 2D media and selection weight), and
//! RULES (per-tile-pair adjacency permissions, optionally scoped to one relation).
//!
//! The SOLVE is never stored here: it is an inference (`../💡️inferences/🦀️.rs`) over this spec.
//! Only the PROBLEM is authored; the assignment, the contradiction verdict and the entropy map are
//! all derived.
//!
//! Every id-keyed collection is kept in CANONICAL ASCENDING `id` ORDER: each mutation inserts at
//! `crate::schema::mutations::ordered_index`, never at the end, so a delete followed by its own
//! inverse restores a row's POSITION as well as its value (`📓️explore-artifact-taxonomy-template.md`
//! §3.3).

use ::semio_framework_schema::ArtifactSchema;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot;

//#region 🔖️Ids
pub const WFC_2D_DOCUMENT_SCHEMA: &str = "s.wfc.wfc2d";
/// 🔗 The relation string an edge carries when the author names no particular adjacency class — the
/// single-relation case assembly's graph route always ran.
pub const WFC_2D_DEFAULT_RELATION: &str = "adjacent";
//#endregion 🔖️Ids

//#region 🔖️StdioKinds
/// 📥️ The stdio formats the wfc2d document is read from.
pub const WFC_2D_IMPORT_STDIO_KINDS: &[&str] = &["stdio.json", "stdio.txt"];
/// 📤️ The stdio formats the wfc2d picture and document are written as.
pub const WFC_2D_EXPORT_STDIO_KINDS: &[&str] = &["stdio.dwg", "stdio.dxf", "stdio.json", "stdio.pdf", "stdio.png", "stdio.svg", "stdio.txt"];
//#endregion 🔖️StdioKinds

//#region 🔖️Color
/// 🎨 One straight-alpha sRGB colour, 0–255 per channel — the one colour vocabulary every media
/// variant shares, so a palette entry and a vector fill are the same type.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ToValue, FromValue, Default, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Wfc2dColor {
    pub r: u32,
    pub g: u32,
    pub b: u32,
    pub a: u32,
}
//#endregion 🔖️Color

//#region 🔖️Media
/// 📍️ The one target point of a move or line segment.
#[derive(Clone, Copy, Debug, PartialEq, ToValue, FromValue, Default, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct Wfc2dSegmentTo {
    pub to: [f64; 2],
}

/// 〰️ A quadratic curve segment: one control point and a target.
#[derive(Clone, Copy, Debug, PartialEq, ToValue, FromValue, Default, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct Wfc2dSegmentQuad {
    pub ctrl: [f64; 2],
    pub to: [f64; 2],
}

/// 🌀️ A cubic curve segment: two control points and a target.
#[derive(Clone, Copy, Debug, PartialEq, ToValue, FromValue, Default, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct Wfc2dSegmentCubic {
    pub ctrl1: [f64; 2],
    pub ctrl2: [f64; 2],
    pub to: [f64; 2],
}

/// ✏️ One path command in TILE SPACE (`0.0..=1.0` on both axes) — an SVG-flavoured subset, drawn
/// scaled into whatever rectangle the slot occupies. Each drawing variant carries its own record so
/// the persisted form stays externally tagged (`{"Line": {"to": [..]}}`).
#[derive(Clone, Copy, Debug, PartialEq, ToValue, FromValue, Default, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum Wfc2dPathSegment {
    #[default]
    Close,
    Move(Wfc2dSegmentTo),
    Line(Wfc2dSegmentTo),
    Quad(Wfc2dSegmentQuad),
    Cubic(Wfc2dSegmentCubic),
}

/// 🖍️ One filled/stroked subpath of a vector tile.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, Default, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Wfc2dVectorPath {
    #[value(default)]
    pub segments: Vec<Wfc2dPathSegment>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<Wfc2dColor>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub stroke: Option<Wfc2dColor>,
    #[value(default)]
    pub stroke_width: f64,
}

/// 🎨 Palette-indexed inline pixels of a bitmap tile.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, Default, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct Wfc2dBitmapMedia {
    pub width: u32,
    pub height: u32,
    pub palette: Vec<Wfc2dColor>,
    pub pixels: String,
}

/// 🖍️ Tile-space paths of a vector tile.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, Default, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct Wfc2dVectorMedia {
    pub paths: Vec<Wfc2dVectorPath>,
}

/// 🖼️ The composed child image a tile addresses.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct Wfc2dImageMedia {
    pub child: store::os_store::artifact_child::ArtifactChild<SemioImageSnapshot>,
}

/// 🖼️ What a tile actually LOOKS like. `Bitmap` carries palette-indexed pixels inline (row-major,
/// base64 of one byte per pixel); `Vector` carries tile-space paths inline; `Image` addresses an
/// `s.stdio.semio@v1/image` document instead.
///
/// 🚧️ `Image` is carried and round-trips, but this artifact declares NO `#[child]` slot for it: the
/// handle is reachable only through `tiles[].media`, which `ArtifactSchema`'s child enumeration
/// cannot see, so a host never hydrates it and the preview window draws an outline placeholder for
/// such a tile. Wiring composed-child hydration (genesis pack, `SemioMembers` on both surfaces) is a
/// real remaining increment, deliberately out of this slice — every bundled example uses `Vector`.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, Default, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum Wfc2dTileMedia {
    #[default]
    Empty,
    Bitmap(Wfc2dBitmapMedia),
    Vector(Wfc2dVectorMedia),
    Image(Wfc2dImageMedia),
}
//#endregion 🔖️Media

//#region 🔖️Tile
/// 🀄️ One placeable tile — the WFC pattern alphabet. `weight` is the selection bias the engine's
/// `WeightTable` consumes; `media` is what the preview window paints into a solved slot.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, Default, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Wfc2dTile {
    pub id: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    pub weight: f64,
    #[value(default)]
    pub media: Wfc2dTileMedia,
}
//#endregion 🔖️Tile

//#region 🔖️Slot
/// 📍 One position the solver must fill — a free rectangle, never a grid cell.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, Default, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Wfc2dSlot {
    pub id: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    /// 🔒 A hard pre-assignment the solve must respect — a domain restriction feeding the solver,
    /// never written back by it.
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub pinned_tile_id: Option<String>,
    /// 🚧️ The only tiles the solve may place here, ascending and unique; empty means every tile.
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_tile_ids: Vec<String>,
}

impl Wfc2dSlot {
    /// 📌️ Whether the restriction bars `tile`, which then cannot be pinned here.
    pub fn excludes(&self, tile: &str) -> bool {
        !self.allowed_tile_ids.is_empty() && !self.allowed_tile_ids.iter().any(|allowed| allowed == tile)
    }
}

/// 🔗 One adjacency edge between two slots. `relation` names the adjacency CLASS (`"adjacent"`,
/// `"above"`, `"ring"`, …); each distinct string compiles to its own `RelationId` in the model, so
/// rules can be scoped per class.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, Default, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Wfc2dSlotEdge {
    pub id: String,
    pub from_slot_id: String,
    pub to_slot_id: String,
    pub relation: String,
}
//#endregion 🔖️Slot

//#region 🔖️Rule
/// ⛓️ One adjacency permission between two tile ids. `relation: None` means EVERY relation class;
/// `allowed: false` is a hard deny and always wins over any allow of the same pair.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, Default, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Wfc2dRule {
    pub id: String,
    pub tile_a_id: String,
    pub tile_b_id: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub relation: Option<String>,
    pub allowed: bool,
}
//#endregion 🔖️Rule

//#region 🔖️Solver
/// 🎯️ Which unresolved slot the solver collapses next.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "kebab-case")]
pub enum Wfc2dHeuristic {
    Mrv,
    #[default]
    WeightedEntropy,
    Scanline,
}

/// 🎰️ How a failed attempt's backtrack budget is scheduled.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "kebab-case")]
pub enum Wfc2dRestartKind {
    #[default]
    Never,
    Fixed,
    Geometric,
    Luby,
}

impl Wfc2dHeuristic {
    /// 🔤️ The canonical token used by the text and sqlite codecs.
    pub const fn as_str(self) -> &'static str { match self { Self::Mrv => "mrv", Self::WeightedEntropy => "weighted-entropy", Self::Scanline => "scanline" } }
    /// 🛬️ Resolves one canonical solver token.
    pub fn from_token(value: &str) -> Result<Self, &'static str> { match value { "mrv" => Ok(Self::Mrv), "weighted-entropy" => Ok(Self::WeightedEntropy), "scanline" => Ok(Self::Scanline), _ => Err("wfc2d solver heuristic differs / Solver-Heuristik von wfc2d weicht ab") } }
}

impl Wfc2dRestartKind {
    /// 🔤️ The canonical token used by the text and sqlite codecs.
    pub const fn as_str(self) -> &'static str { match self { Self::Never => "never", Self::Fixed => "fixed", Self::Geometric => "geometric", Self::Luby => "luby" } }
    /// 🛬️ Resolves one canonical restart token.
    pub fn from_token(value: &str) -> Result<Self, &'static str> { match value { "never" => Ok(Self::Never), "fixed" => Ok(Self::Fixed), "geometric" => Ok(Self::Geometric), "luby" => Ok(Self::Luby), _ => Err("wfc2d solver restart kind differs / Art des Solver-Neustarts von wfc2d weicht ab") } }
}

/// 🔁️ The restart schedule: `base` is the budget unit of `fixed`/`geometric`/`luby`, `factor` the growth of `geometric`.
#[derive(Clone, Copy, Debug, PartialEq, Default, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Wfc2dRestart {
    pub kind: Wfc2dRestartKind,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<u64>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub factor: Option<f64>,
}

/// ⚙️ The persisted solver settings of the document, authored only via `change-solver`. The default is the
/// unbounded single-attempt weighted-entropy search; `Wfc2dSolver::validate` states the canonical shape.
#[derive(Clone, Copy, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Wfc2dSolver {
    pub heuristic: Wfc2dHeuristic,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub max_backtracks: Option<u64>,
    pub restart: Wfc2dRestart,
    pub max_attempts: u32,
}

impl Default for Wfc2dSolver {
    fn default() -> Self {
        Self { heuristic: Wfc2dHeuristic::WeightedEntropy, max_backtracks: None, restart: Wfc2dRestart::default(), max_attempts: 1 }
    }
}

impl Wfc2dSolver {
    /// 🧩️ Builds a validated solver from the flat document fields.
    pub fn from_parts(heuristic: &str, max_backtracks: Option<u64>, kind: &str, base: Option<u64>, factor: Option<f64>, max_attempts: u64) -> Result<Self, &'static str> {
        let solver = Self { heuristic: Wfc2dHeuristic::from_token(heuristic)?, max_backtracks, restart: Wfc2dRestart { kind: Wfc2dRestartKind::from_token(kind)?, base, factor }, max_attempts: u32::try_from(max_attempts).map_err(|_| "wfc2d solver maxAttempts exceeds u32 / Solver-maxAttempts von wfc2d überschreitet u32")? };
        solver.validate()?;
        Ok(solver)
    }

    /// ✅ `maxAttempts >= 1`; `never` carries no `base`/`factor`; `fixed`/`luby` carry `base >= 1` only; `geometric` carries `base >= 1` and a finite `factor > 1`.
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.max_attempts == 0 {
            return Err("wfc2d solver maxAttempts must be at least 1 / Solver-maxAttempts von wfc2d muss mindestens 1 sein");
        }
        let Wfc2dRestart { kind, base, factor } = self.restart;
        match (kind, base, factor) {
            (Wfc2dRestartKind::Never, None, None) => Ok(()),
            (Wfc2dRestartKind::Never, _, _) => Err("wfc2d solver restart never carries no base or factor / der wfc2d-Neustart never führt weder Basis noch Faktor"),
            (Wfc2dRestartKind::Fixed | Wfc2dRestartKind::Luby, Some(base), None) if base >= 1 => Ok(()),
            (Wfc2dRestartKind::Fixed | Wfc2dRestartKind::Luby, _, _) => Err("wfc2d solver restart fixed and luby carry a base of at least 1 and no factor / die wfc2d-Neustarts fixed und luby führen eine Basis von mindestens 1 und keinen Faktor"),
            (Wfc2dRestartKind::Geometric, Some(base), Some(factor)) if base >= 1 && factor.is_finite() && factor > 1.0 => Ok(()),
            (Wfc2dRestartKind::Geometric, _, _) => Err("wfc2d solver restart geometric carries a base of at least 1 and a finite factor above 1 / der wfc2d-Neustart geometric führt eine Basis von mindestens 1 und einen endlichen Faktor über 1"),
        }
    }

    /// 🧾 The single-line canonical text `heuristic;maxBacktracks;kind;base;factor;maxAttempts` (absent parts empty) the sqlite projection stores.
    pub fn to_canonical_text(&self) -> String {
        let heuristic = self.heuristic.as_str();
        let kind = self.restart.kind.as_str();
        let part = |value: Option<String>| value.unwrap_or_default();
        format!("{heuristic};{};{kind};{};{};{}", part(self.max_backtracks.map(|v| v.to_string())), part(self.restart.base.map(|v| v.to_string())), part(self.restart.factor.map(|v| v.to_string())), self.max_attempts)
    }

    /// 📜️ Parses [`Self::to_canonical_text`]; refuses anything that is not exactly its canonical, valid form.
    pub fn from_canonical_text(text: &str) -> Result<Self, &'static str> {
        let parts: Vec<&str> = text.split(';').collect();
        let [heuristic, max_backtracks, kind, base, factor, max_attempts] = parts.as_slice() else { return Err("wfc2d solver text needs six fields / Solver-Text von wfc2d braucht sechs Felder") };
        let heuristic = Wfc2dHeuristic::from_token(heuristic)?;
        let kind = Wfc2dRestartKind::from_token(kind)?;
        fn optional<T: std::str::FromStr>(text: &str) -> Result<Option<T>, &'static str> {
            if text.is_empty() { Ok(None) } else { text.parse().map(Some).map_err(|_| "wfc2d solver number differs / Solver-Zahl von wfc2d weicht ab") }
        }
        let solver = Self {
            heuristic,
            max_backtracks: optional(max_backtracks)?,
            restart: Wfc2dRestart { kind, base: optional(base)?, factor: optional(factor)? },
            max_attempts: max_attempts.parse().map_err(|_| "wfc2d solver maxAttempts differs / Solver-maxAttempts von wfc2d weicht ab")?,
        };
        solver.validate()?;
        if solver.to_canonical_text() != text {
            return Err("wfc2d solver text is not canonical / Solver-Text von wfc2d ist nicht kanonisch");
        }
        Ok(solver)
    }
}
//#endregion 🔖️Solver

//#region 🔖️Snapshot
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, ArtifactSchema, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase")]
#[artifact_schema(id = "s.wfc.wfc2d")]
pub struct Wfc2dSnapshot {
    #[state(artifact)]
    pub schema: String,
    /// 🎲 Deterministic solve seed — PERSISTED, authored only via `change-seed`, never ambient, so
    /// the solve inference's `DepHash` caching stays sound.
    #[state(artifact)]
    pub seed: u64,
    /// ⚙️ Persisted solver settings — authored only via `change-solver`; the headless inference and the interactive fill
    /// read this one field, so a cached solve equals the interactive preview.
    #[state(artifact)]
    pub solver: Wfc2dSolver,
    #[state(artifact)]
    #[value(default)]
    pub slots: Vec<Wfc2dSlot>,
    #[state(artifact)]
    #[value(default)]
    pub edges: Vec<Wfc2dSlotEdge>,
    #[state(artifact)]
    #[value(default)]
    pub tiles: Vec<Wfc2dTile>,
    #[state(artifact)]
    #[value(default)]
    pub rules: Vec<Wfc2dRule>,
}

impl Default for Wfc2dSnapshot {
    fn default() -> Self {
        Self { schema: WFC_2D_DOCUMENT_SCHEMA.into(), seed: 0, solver: Wfc2dSolver::default(), slots: Vec::new(), edges: Vec::new(), tiles: Vec::new(), rules: Vec::new() }
    }
}
//#endregion 🔖️Snapshot

//#region 🔖️Addressing
pub fn slot_index(snapshot: &Wfc2dSnapshot, id: &str) -> Option<usize> {
    snapshot.slots.iter().position(|slot| slot.id == id)
}
pub fn edge_index(snapshot: &Wfc2dSnapshot, id: &str) -> Option<usize> {
    snapshot.edges.iter().position(|edge| edge.id == id)
}
pub fn tile_index(snapshot: &Wfc2dSnapshot, id: &str) -> Option<usize> {
    snapshot.tiles.iter().position(|tile| tile.id == id)
}
pub fn rule_index(snapshot: &Wfc2dSnapshot, id: &str) -> Option<usize> {
    snapshot.rules.iter().position(|rule| rule.id == id)
}

/// 🔗 Every distinct edge relation string, ascending — the model's relation universe.
pub fn relations(snapshot: &Wfc2dSnapshot) -> Vec<String> {
    let mut names: Vec<String> = snapshot.edges.iter().map(|edge| edge.relation.clone()).collect();
    names.sort();
    names.dedup();
    names
}
//#endregion 🔖️Addressing

//#region 🧪️Tests

//#endregion 🧪️Tests




/// 🔑️ The identity of a `Wfc2dSlot` inside its list delta.
impl semio_os_kernel::list_delta::Keyed for Wfc2dSlot {
    type Key = String;
    fn key(&self) -> String {
        self.id.clone()
    }
}

/// 🔑️ The identity of a `Wfc2dSlotEdge` inside its list delta.
impl semio_os_kernel::list_delta::Keyed for Wfc2dSlotEdge {
    type Key = String;
    fn key(&self) -> String {
        self.id.clone()
    }
}

/// 🔑️ The identity of a `Wfc2dTile` inside its list delta.
impl semio_os_kernel::list_delta::Keyed for Wfc2dTile {
    type Key = String;
    fn key(&self) -> String {
        self.id.clone()
    }
}

/// 🔑️ The identity of a `Wfc2dRule` inside its list delta.
impl semio_os_kernel::list_delta::Keyed for Wfc2dRule {
    type Key = String;
    fn key(&self) -> String {
        self.id.clone()
    }
}

//#region 🗜️PackedSlots
/// 🕳️ The packed word of a slot that holds nothing.
pub const WFC_2D_NO_TILE: u16 = u16::MAX;

/// 🗜️ One little-endian u16 per listed entry as padded base64: the words of 65536 slots are 174764 characters.
pub fn pack_slot_words(words: &[u16]) -> String {
    base64_codec::base64_standard_encode(words.iter().flat_map(|word| word.to_le_bytes()).collect::<Vec<u8>>())
}

/// 🔓️ The words of exactly `slots` slots, else `None`.
pub fn unpack_slot_words(cells: &str, slots: usize) -> Option<Vec<u16>> {
    let bytes = base64_codec::base64_standard_decode(cells).ok()?;
    (bytes.len() == slots.checked_mul(2)?).then(|| bytes.chunks_exact(2).map(|pair| u16::from_le_bytes([pair[0], pair[1]])).collect())
}

/// 🪪️ SHA-256 hex over the slot ids and then the tile ids in document order, every id after its u32 LE byte length and the two lists separated by four 0xFF bytes: what words by position are indexed against.
pub fn slot_layout_digest(snapshot: &Wfc2dSnapshot) -> String {
    let mut bytes = Vec::new();
    let mut push = |id: &str| {
        bytes.extend_from_slice(&(id.len() as u32).to_le_bytes());
        bytes.extend_from_slice(id.as_bytes());
    };
    snapshot.slots.iter().for_each(|slot| push(&slot.id));
    bytes.extend_from_slice(&u32::MAX.to_le_bytes());
    let mut push = |id: &str| {
        bytes.extend_from_slice(&(id.len() as u32).to_le_bytes());
        bytes.extend_from_slice(id.as_bytes());
    };
    snapshot.tiles.iter().for_each(|tile| push(&tile.id));
    semio_framework_hash::sha256_hex(&bytes)
}
//#endregion 🗜️PackedSlots

#[cfg(test)]
mod solver_token_tests {
    use super::*;

    #[test]
    fn canonical_solver_tokens_round_trip_and_refuse_invalid_fields() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("solver-tokens.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let text = row["text"].as_str().unwrap();
            let parsed = Wfc2dSolver::from_canonical_text(text);
            assert_eq!(parsed.is_ok(), row["valid"].as_bool().unwrap(), "{text}");
            if let Ok(solver) = parsed {
                assert_eq!(solver.to_canonical_text(), text);
                assert_eq!(Wfc2dSolver::from_parts(solver.heuristic.as_str(), solver.max_backtracks, solver.restart.kind.as_str(), solver.restart.base, solver.restart.factor, u64::from(solver.max_attempts)).unwrap(), solver);
            }
        }
        assert!(Wfc2dSolver::from_parts("mrv", None, "never", None, None, u64::from(u32::MAX) + 1).is_err());
    }
}
