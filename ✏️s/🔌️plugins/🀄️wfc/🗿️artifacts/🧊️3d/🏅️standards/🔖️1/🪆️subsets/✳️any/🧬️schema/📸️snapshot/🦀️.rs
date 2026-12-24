//! 🧊️ `Wfc3dSnapshot` — the persisted WFC PROBLEM for an arbitrary 3d slot graph: SLOTS (boxed
//! positions in space, the solver variables), EDGES (the adjacency graph constraints propagate
//! over, each carrying a named `relation`), TILES (the placeable catalogue, each with a weight and
//! a 3d medium) and RULES (which tile pair a relation admits). The SOLVE is never stored here: it
//! is an inference over this spec (`../💡️inferences/🦀️.rs`), never mutation-authored state.

use ::semio_framework_schema::ArtifactSchema;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot;

//#region 🔖️Ids
pub const WFC3D_DOCUMENT_SCHEMA: &str = "s.wfc.wfc3d";
/// 📥️ The stdio kinds a `wfc3d` document is read from.
pub const WFC3D_IMPORT_STDIO_KINDS: &[&str] = &["stdio.json", "stdio.txt"];
/// 📤️ The stdio kinds a `wfc3d` document is written as.
pub const WFC3D_EXPORT_STDIO_KINDS: &[&str] = &["stdio.gltf", "stdio.json", "stdio.obj", "stdio.ply", "stdio.png", "stdio.stl", "stdio.txt"];
//#endregion 🔖️Ids

//#region 🔖️Media
/// 🎨️ One straight 8-bit RGBA colour — the shared colour vocabulary every `wfc` artifact declares
/// locally (no cross-artifact crate import for a four-byte record).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

/// 🥽️ What one tile LOOKS like in three dimensions — either geometry authored inline in tile space
/// (a unit box, `positions` as xyz triples indexed by `indices`), or a handle into a composed
/// `s.stdio.semio@v1/mesh` child (`remodel`'s precedent). Inline geometry keeps a small catalogue
/// self-contained; a child keeps a large one out of the document.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "camelCase")]
pub enum TileMedia3d {
    Mesh {
        #[value(default)]
        positions: Vec<f64>,
        #[value(default)]
        indices: Vec<u32>,
        #[value(default, skip_serializing_if = "Option::is_none")]
        color: Option<Color>,
    },
    MeshChild {
        child: store::os_store::artifact_child::ArtifactChild<SemioMeshSnapshot>,
    },
}

impl Default for TileMedia3d {
    fn default() -> Self {
        Self::Mesh { positions: Vec::new(), indices: Vec::new(), color: None }
    }
}

/// 🀄️ One placeable tile — `weight` is the selection bias the solver's `WeightTable` reads, `media`
/// is what the preview draws where the tile lands.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Tile {
    pub id: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    pub weight: f64,
    pub media: TileMedia3d,
}
//#endregion 🔖️Media

//#region 🔖️Slot
/// 📍 One position in the graph — a solver variable. `x`/`y`/`z` place its box's MINIMUM corner and
/// `width`/`height`/`depth` its extent, so tile media authored in the unit box `0..1` is placed at the
/// slot's origin and scaled by its extent. The solved tile assignment lives in the inference result,
/// never here.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Slot3d {
    pub id: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub width: f64,
    pub height: f64,
    pub depth: f64,
    /// 🔒 Optional user-pinned tile id — a hard pre-assignment the solve must respect.
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub pinned_tile_id: Option<String>,
    /// 🚧️ Tile ids the solve may place here, sorted and unique; empty admits every tile.
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub restricted_tile_ids: Vec<String>,
}

/// 🔗 One adjacency EDGE between two slots. `relation` names the constraint channel: every distinct
/// string becomes its own `RelationId` in the compiled model, so "above"/"beside" can admit
/// different tile pairs over the same topology.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct SlotEdge {
    pub id: String,
    pub from_slot_id: String,
    pub to_slot_id: String,
    pub relation: String,
}
//#endregion 🔖️Slot

//#region 🔖️Rule
/// ⛓️ One adjacency rule over an UNORDERED tile pair. The rules ARE the compatibility table: they
/// compile onto an empty model, so a pair no rule mentions is FORBIDDEN. `allowed: true` admits the
/// pair, `allowed: false` forbids it and always wins over an admitting rule, and `relation: None`
/// states the rule for every relation at once.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct GraphRule {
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
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, ToValue, FromValue, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "kebab-case")]
pub enum Wfc3dHeuristic {
    Mrv,
    #[default]
    WeightedEntropy,
    Scanline,
}

/// 🎰️ How a failed attempt's backtrack budget is scheduled.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, ToValue, FromValue, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "kebab-case")]
pub enum Wfc3dRestartKind {
    #[default]
    Never,
    Fixed,
    Geometric,
    Luby,
}

/// 🔁️ The restart schedule: `base` is the budget unit of `fixed`/`geometric`/`luby`, `factor` the growth of `geometric`.
#[derive(Clone, Copy, Debug, PartialEq, Default, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Wfc3dRestart {
    pub kind: Wfc3dRestartKind,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<u64>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub factor: Option<f64>,
}

/// ⚙️ The persisted solver settings of the document, authored only via `change-solver`. The default is the
/// unbounded single-attempt weighted-entropy search and is omitted from every carrier;
/// [`Wfc3dSolver::validate`] states the canonical shape and [`Wfc3dSolver::job_config`] is the one mapping onto the engine.
#[derive(Clone, Copy, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Wfc3dSolver {
    pub heuristic: Wfc3dHeuristic,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub max_backtracks: Option<u64>,
    pub restart: Wfc3dRestart,
    pub max_attempts: u32,
}

impl Default for Wfc3dSolver {
    fn default() -> Self {
        Self { heuristic: Wfc3dHeuristic::WeightedEntropy, max_backtracks: None, restart: Wfc3dRestart::default(), max_attempts: 1 }
    }
}

impl Wfc3dHeuristic {
    pub fn as_str(self) -> &'static str {
        match self {
            Wfc3dHeuristic::Mrv => "mrv",
            Wfc3dHeuristic::WeightedEntropy => "weighted-entropy",
            Wfc3dHeuristic::Scanline => "scanline",
        }
    }
}

impl Wfc3dRestartKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Wfc3dRestartKind::Never => "never",
            Wfc3dRestartKind::Fixed => "fixed",
            Wfc3dRestartKind::Geometric => "geometric",
            Wfc3dRestartKind::Luby => "luby",
        }
    }
}

impl Wfc3dSolver {
    pub fn from_parts(heuristic: &str, max_backtracks: Option<u64>, kind: &str, base: Option<u64>, factor: Option<f64>, max_attempts: u64) -> Result<Self, &'static str> {
        let max_attempts = u32::try_from(max_attempts).map_err(|_| "wfc3d solver maxAttempts differs / Solver-maxAttempts von wfc3d weicht ab")?;
        let heuristic = match heuristic {
            "mrv" => Wfc3dHeuristic::Mrv,
            "weighted-entropy" => Wfc3dHeuristic::WeightedEntropy,
            "scanline" => Wfc3dHeuristic::Scanline,
            _ => return Err("wfc3d solver heuristic differs / Solver-Heuristik von wfc3d weicht ab"),
        };
        let kind = match kind {
            "never" => Wfc3dRestartKind::Never,
            "fixed" => Wfc3dRestartKind::Fixed,
            "geometric" => Wfc3dRestartKind::Geometric,
            "luby" => Wfc3dRestartKind::Luby,
            _ => return Err("wfc3d solver restart kind differs / Neustartart des wfc3d-Solvers weicht ab"),
        };
        let solver = Self { heuristic, max_backtracks, restart: Wfc3dRestart { kind, base, factor }, max_attempts };
        solver.validate()?;
        Ok(solver)
    }

    /// 🪶 Whether these are the default settings, which no carrier stores.
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    /// ✅ `maxAttempts >= 1`; `never` carries no `base`/`factor`; `fixed`/`luby` carry `base >= 1` only; `geometric` carries `base >= 1` and a finite `factor > 1`.
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.max_attempts == 0 {
            return Err("wfc3d solver maxAttempts must be at least 1 / Solver-maxAttempts von wfc3d muss mindestens 1 sein");
        }
        let Wfc3dRestart { kind, base, factor } = self.restart;
        match (kind, base, factor) {
            (Wfc3dRestartKind::Never, None, None) => Ok(()),
            (Wfc3dRestartKind::Never, _, _) => Err("wfc3d solver restart never carries no base or factor / der Neustart never des wfc3d-Solvers hat weder Basis noch Faktor"),
            (Wfc3dRestartKind::Fixed | Wfc3dRestartKind::Luby, Some(base), None) if base >= 1 => Ok(()),
            (Wfc3dRestartKind::Fixed | Wfc3dRestartKind::Luby, _, _) => Err("wfc3d solver restart fixed and luby carry a base of at least 1 and no factor / die Neustarts fixed und luby des wfc3d-Solvers haben eine Basis von mindestens 1 und keinen Faktor"),
            (Wfc3dRestartKind::Geometric, Some(base), Some(factor)) if base >= 1 && factor.is_finite() && factor > 1.0 => Ok(()),
            (Wfc3dRestartKind::Geometric, _, _) => Err("wfc3d solver restart geometric carries a base of at least 1 and a finite factor above 1 / der geometrische Neustart des wfc3d-Solvers hat eine Basis von mindestens 1 und einen endlichen Faktor über 1"),
        }
    }

    /// ⚙️ The engine settings these map to — the single mapping the headless inference and the interactive fill both read, so a cached solve equals the interactive preview.
    pub fn job_config(&self) -> semio_s_plugin_wfc_engine::job::WfcJobConfig {
        use semio_s_plugin_wfc_engine::job::{ObserveHeuristic, RestartSchedule};
        let base = self.restart.base.unwrap_or(1);
        semio_s_plugin_wfc_engine::job::WfcJobConfig {
            heuristic: match self.heuristic {
                Wfc3dHeuristic::Mrv => ObserveHeuristic::Mrv,
                Wfc3dHeuristic::WeightedEntropy => ObserveHeuristic::WeightedEntropy,
                Wfc3dHeuristic::Scanline => ObserveHeuristic::Scanline,
            },
            max_backtracks: self.max_backtracks,
            restart: match self.restart.kind {
                Wfc3dRestartKind::Never => RestartSchedule::Never,
                Wfc3dRestartKind::Fixed => RestartSchedule::Fixed(base),
                Wfc3dRestartKind::Geometric => RestartSchedule::Geometric { base, factor: self.restart.factor.unwrap_or(2.0) },
                Wfc3dRestartKind::Luby => RestartSchedule::Luby(base),
            },
            max_attempts: self.max_attempts,
            ..Default::default()
        }
    }

    /// 🧾 The single-line canonical text `heuristic;maxBacktracks;kind;base;factor;maxAttempts` (absent parts empty) the sqlite and text carriers store.
    pub fn to_canonical_text(&self) -> String {
        let heuristic = self.heuristic.as_str();
        let kind = self.restart.kind.as_str();
        let part = |value: Option<String>| value.unwrap_or_default();
        format!("{heuristic};{};{kind};{};{};{}", part(self.max_backtracks.map(|v| v.to_string())), part(self.restart.base.map(|v| v.to_string())), part(self.restart.factor.map(|v| v.to_string())), self.max_attempts)
    }

    /// 📜️ Parses [`Self::to_canonical_text`]; refuses anything that is not exactly its canonical, valid form.
    pub fn from_canonical_text(text: &str) -> Result<Self, &'static str> {
        let parts: Vec<&str> = text.split(';').collect();
        let [heuristic, max_backtracks, kind, base, factor, max_attempts] = parts.as_slice() else { return Err("wfc3d solver text needs six fields / Solver-Text von wfc3d braucht sechs Felder") };
        fn optional<T: std::str::FromStr>(text: &str) -> Result<Option<T>, &'static str> {
            if text.is_empty() { Ok(None) } else { text.parse().map(Some).map_err(|_| "wfc3d solver number differs / Solver-Zahl von wfc3d weicht ab") }
        }
        let solver = Self::from_parts(
            heuristic, optional(max_backtracks)?, kind, optional(base)?, optional(factor)?,
            max_attempts.parse().map_err(|_| "wfc3d solver maxAttempts differs / Solver-maxAttempts von wfc3d weicht ab")?,
        )?;
        if solver.to_canonical_text() != text {
            return Err("wfc3d solver text is not canonical / Solver-Text von wfc3d ist nicht kanonisch");
        }
        Ok(solver)
    }
}
//#endregion 🔖️Solver

//#region 🔖️Snapshot
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, ArtifactSchema, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase")]
#[artifact_schema(id = "s.wfc.wfc3d")]
pub struct Wfc3dSnapshot {
    #[state(artifact)]
    pub schema: String,
    /// 🎲 Deterministic solve seed — PERSISTED, authored only via `change-seed`, never ambient: the
    /// solve inference's `DepHash` caching is sound only while `compute` is a pure function of
    /// snapshot content, seed included.
    #[state(artifact)]
    pub seed: u64,
    /// ⚙️ Persisted solver settings — authored only via `change-solver`; the headless inference and the interactive fill
    /// read this one field, so a cached solve equals the interactive preview. The default is omitted from every carrier.
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Wfc3dSolver::is_default")]
    pub solver: Wfc3dSolver,
    #[state(artifact)]
    #[value(default)]
    pub slots: Vec<Slot3d>,
    #[state(artifact)]
    #[value(default)]
    pub edges: Vec<SlotEdge>,
    #[state(artifact)]
    #[value(default)]
    #[child(kind = "s.stdio.semio")]
    pub tiles: Vec<Tile>,
    #[state(artifact)]
    #[value(default)]
    pub rules: Vec<GraphRule>,
}

impl Default for Wfc3dSnapshot {
    fn default() -> Self {
        Self { schema: WFC3D_DOCUMENT_SCHEMA.into(), seed: 0, solver: Wfc3dSolver::default(), slots: Vec::new(), edges: Vec::new(), tiles: Vec::new(), rules: Vec::new() }
    }
}
//#endregion 🔖️Snapshot

//#region 🔖️Domains
/// 🎭️ The per-slot pattern domains the restrictions impose, in slot order with pattern index = index in `snapshot.tiles`; `None` when no slot is restricted.
pub fn allowed_patterns(snapshot: &Wfc3dSnapshot) -> Option<Vec<semio_s_plugin_wfc_engine::bitset::PatternSet>> {
    use semio_s_plugin_wfc_engine::{bitset::PatternSet, ids::PatternId};
    if snapshot.slots.iter().all(|slot| slot.restricted_tile_ids.is_empty()) {
        return None;
    }
    let domain = |slot: &Slot3d| {
        if slot.restricted_tile_ids.is_empty() {
            return PatternSet::new_full(snapshot.tiles.len());
        }
        let mut allowed = PatternSet::new_empty(snapshot.tiles.len());
        for (index, tile) in snapshot.tiles.iter().enumerate() {
            if slot.restricted_tile_ids.contains(&tile.id) {
                allowed.set(PatternId::from_index(index), true);
            }
        }
        allowed
    };
    Some(snapshot.slots.iter().map(domain).collect())
}
//#endregion 🔖️Domains

//#region 🔖️Addressing
pub fn slot_index(snapshot: &Wfc3dSnapshot, id: &str) -> Option<usize> {
    snapshot.slots.iter().position(|slot| slot.id == id)
}
pub fn edge_index(snapshot: &Wfc3dSnapshot, id: &str) -> Option<usize> {
    snapshot.edges.iter().position(|edge| edge.id == id)
}
pub fn tile_index(snapshot: &Wfc3dSnapshot, id: &str) -> Option<usize> {
    snapshot.tiles.iter().position(|tile| tile.id == id)
}
pub fn rule_index(snapshot: &Wfc3dSnapshot, id: &str) -> Option<usize> {
    snapshot.rules.iter().position(|rule| rule.id == id)
}

/// 🔤️ Where an id-keyed member belongs in its collection's canonical (lexicographic by id) order —
/// the insertion index every `create-*` builder uses so a collection stays sorted and a removal is
/// point-invertible back to exactly the position it left.
pub fn canonical_insertion_index(ids: impl IntoIterator<Item = String>, id: &str) -> usize {
    ids.into_iter().filter(|existing| existing.as_str() < id).count()
}

/// 🔤️ The canonical insertion index for one new slot id.
pub fn canonical_slot_index(snapshot: &Wfc3dSnapshot, id: &str) -> usize {
    canonical_insertion_index(snapshot.slots.iter().map(|slot| slot.id.clone()), id)
}

/// 🔤️ The canonical insertion index for one new edge id.
pub fn canonical_edge_index(snapshot: &Wfc3dSnapshot, id: &str) -> usize {
    canonical_insertion_index(snapshot.edges.iter().map(|edge| edge.id.clone()), id)
}

/// 🔤️ The canonical insertion index for one new tile id.
pub fn canonical_tile_index(snapshot: &Wfc3dSnapshot, id: &str) -> usize {
    canonical_insertion_index(snapshot.tiles.iter().map(|tile| tile.id.clone()), id)
}

/// 🔤️ The canonical insertion index for one new rule id.
pub fn canonical_rule_index(snapshot: &Wfc3dSnapshot, id: &str) -> usize {
    canonical_insertion_index(snapshot.rules.iter().map(|rule| rule.id.clone()), id)
}
//#endregion 🔖️Addressing

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests




/// 🧸️ Projects each tile through its declared media branch.
impl semio_framework_schema_composition::ChildFieldRefs for Tile {
 const MANY:bool=false;
 fn visit_child_field<'a,V:semio_framework_schema_composition::ChildRefVisitor<'a>>(&'a self,slot:&'static str,visitor:&mut V)->Result<(),V::Error>{visitor.step()?;semio_framework_schema_composition::ChildFieldRefs::visit_child_field(&self.media,slot,visitor)}
}
/// 🧸️ Inline geometry contributes no child identity.
impl semio_framework_schema_composition::ChildFieldRefs for TileMedia3d {
 const MANY:bool=false;
 fn visit_child_field<'a,V:semio_framework_schema_composition::ChildRefVisitor<'a>>(&'a self,slot:&'static str,visitor:&mut V)->Result<(),V::Error>{visitor.step()?;match self{Self::Mesh{..}=>Ok(()),Self::MeshChild{child}=>semio_framework_schema_composition::ChildFieldRefs::visit_child_field(child,slot,visitor)}}
}
/// 👁️ Admits a nested tile media child into the genuine captured source.
impl<R:semio_framework_schema_composition::ChildReadSource> semio_framework_schema_composition::ChildFieldReadAdmission<R> for Tile {
 fn admit_child_field(&self,slot:&'static str,source:&mut R)->Result<(),R::Error>{source.step()?;semio_framework_schema_composition::ChildFieldReadAdmission::admit_child_field(&self.media,slot,source)}
}
/// 👁️ Retains the exact Semio mesh snapshot type at the source admission.
impl<R:semio_framework_schema_composition::ChildReadSource> semio_framework_schema_composition::ChildFieldReadAdmission<R> for TileMedia3d {
 fn admit_child_field(&self,slot:&'static str,source:&mut R)->Result<(),R::Error>{source.step()?;if let Self::MeshChild{child}=self{source.step()?;source.child::<SemioMeshSnapshot>(slot,semio_framework_schema_composition::ChildRefFields{child_id:&child.child_id,artifact_id:&child.target.artifact_id,artifact_kind:&child.target.dialect.artifact_kind,standard:&child.target.dialect.standard,subset:&child.target.dialect.subset})?;}Ok(())}
}

/// 🔑️ The identity of a `Slot3d` inside its list delta.
impl semio_os_kernel::list_delta::Keyed for Slot3d {
    type Key = String;
    fn key(&self) -> String {
        self.id.clone()
    }
}

/// 🔑️ The identity of a `SlotEdge` inside its list delta.
impl semio_os_kernel::list_delta::Keyed for SlotEdge {
    type Key = String;
    fn key(&self) -> String {
        self.id.clone()
    }
}

/// 🔑️ The identity of a `Tile` inside its list delta.
impl semio_os_kernel::list_delta::Keyed for Tile {
    type Key = String;
    fn key(&self) -> String {
        self.id.clone()
    }
}

/// 🔑️ The identity of a `GraphRule` inside its list delta.
impl semio_os_kernel::list_delta::Keyed for GraphRule {
    type Key = String;
    fn key(&self) -> String {
        self.id.clone()
    }
}

//#region 🗜️PackedSlots
/// 🕳️ The packed word of a slot that holds nothing.
pub const WFC_3D_NO_TILE: u16 = u16::MAX;

/// 🗜️ One little-endian u16 per slot in document order as padded base64: the words of 65536 slots are 174764 characters whatever the ids are.
pub fn pack_slot_words(words: &[u16]) -> String {
    base64_codec::base64_standard_encode(words.iter().flat_map(|word| word.to_le_bytes()).collect::<Vec<u8>>())
}

/// 🔓️ The words of exactly `slots` slots, else `None`.
pub fn unpack_slot_words(cells: &str, slots: usize) -> Option<Vec<u16>> {
    let bytes = base64_codec::base64_standard_decode(cells).ok()?;
    (bytes.len() == slots.checked_mul(2)?).then(|| bytes.chunks_exact(2).map(|pair| u16::from_le_bytes([pair[0], pair[1]])).collect())
}

/// 🪪️ SHA-256 hex over the slot ids and then the tile ids in document order, every id after its u32 LE byte length and the two lists separated by four 0xFF bytes: what packed words are indexed against.
pub fn slot_layout_digest(snapshot: &Wfc3dSnapshot) -> String {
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
