//! 🖼️ BitmapSnapshot — the classic overlapping-model wave function collapse PROBLEM: an INPUT
//! bitmap (palette + owned row-major palette indices), an OUTPUT specification (size and
//! periodicity), the OVERLAPPING MODEL parameters (pattern size `N`, D4 symmetry expansion,
//! periodic input, optional ground colour), and per-pixel PINS the solve must respect. The solved
//! output bitmap, the contradiction verdict and the entropy map are never stored here: they are an
//! INFERENCE (`../💡️inferences/🦀️.rs`) over this spec, exactly as the assembly artifact's own
//! solve is — only the PROBLEM is authored, the SOLUTION is derived.

use ::semio_framework_schema::ArtifactSchema;
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️Ids
pub const WFC_BITMAP_DOCUMENT_SCHEMA: &str = "s.wfc.bitmap";

/// 🎨️ The largest palette a document may carry — one byte per pixel is the whole point of the
/// owned index buffer, so index 255 is the ceiling and 256 entries the count.
pub const BITMAP_MAX_PALETTE: usize = 256;

/// 🖼️ The largest input/output edge length. `512 × 512` is one quarter of a mebibyte of indices,
/// which is what a single `set-input-pixels` region write may carry before the guest's contiguous
/// allocation ceiling (64 KiB, project memory `guest-contiguous-request-ceiling`) is the binding
/// constraint rather than this one.
pub const BITMAP_MAX_EDGE: u32 = 512;
//#endregion 🔖️Ids



//#region 🔖️Color
/// 🎨️ One straight-alpha sRGB palette entry, 0–255 per channel — integers, not floats, so a
/// committed fixture never depends on a float print convention.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct BitmapColor {
    pub r: u32,
    pub g: u32,
    pub b: u32,
    pub a: u32,
}

impl BitmapColor {
    pub const fn opaque(r: u32, g: u32, b: u32) -> Self {
        Self { r, g, b, a: 255 }
    }

    /// 🎨️ The `[r, g, b, a]` 0..1 float quadruple the canvas host's own `fill.color` record takes.
    pub fn to_unit_rgba(self) -> [f64; 4] {
        [f64::from(self.r) / 255.0, f64::from(self.g) / 255.0, f64::from(self.b) / 255.0, f64::from(self.a) / 255.0]
    }
}
//#endregion 🔖️Color

//#region 🔖️Input
/// 🖼️ Authored row-major palette indices, exactly one owned octet per pixel.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::SnapshotProjection)]
#[value(rename_all = "camelCase")]
pub struct BitmapInput {
    pub width: u32,
    pub height: u32,
    pub palette: Vec<BitmapColor>,
    #[value(with = "semio_framework_value::bytes", serialize_controlled_with = "semio_framework_value::bytes::to_value_controlled")]
    pub pixels: Vec<u8>,
}

impl Default for BitmapInput {
    fn default() -> Self {
        Self { width: 1, height: 1, palette: vec![BitmapColor::opaque(0, 0, 0)], pixels: vec![0] }
    }
}

impl BitmapInput {
    /// 🖼️ The owned index buffer borrowed in place, or `None` when its length does not match exactly
    /// `width * height` bytes.
    pub fn indices(&self) -> Option<&[u8]> {
        (self.pixels.len() == (self.width as usize) * (self.height as usize)).then_some(self.pixels.as_slice())
    }

    /// 💧️ The palette index under cell `(x, y)`, `None` outside the sample or for a buffer that does not decode.
    pub fn cell(&self, x: u32, y: u32) -> Option<u8> {
        (x < self.width && y < self.height).then(|| self.indices()).flatten().map(|buffer| buffer[y as usize * self.width as usize + x as usize])
    }

    /// 🪣️ Floods the 4-connected region of equal indices around `(x, y)` with `color`: `None` outside the sample, `Some(None)` when
    /// the region already holds `color`, else the bounding box `(x, y, width, height)` with its repainted row-major pixels.
    pub fn flood_region(&self, x: u32, y: u32, color: u8) -> Option<Option<(u32, u32, u32, u32, Vec<u8>)>> {
        let from = self.cell(x, y)?;
        if from == color {
            return Some(None);
        }
        let buffer = self.indices()?;
        let width = self.width as usize;
        let mut filled = vec![false; buffer.len()];
        let mut stack = vec![y as usize * width + x as usize];
        filled[stack[0]] = true;
        let (mut left, mut top, mut right, mut bottom) = (x, y, x, y);
        while let Some(at) = stack.pop() {
            let (cx, cy) = ((at % width) as u32, (at / width) as u32);
            (left, right, top, bottom) = (left.min(cx), right.max(cx), top.min(cy), bottom.max(cy));
            let neighbours = [(cx > 0).then(|| at - 1), (cx + 1 < self.width).then(|| at + 1), (cy > 0).then(|| at - width), (cy + 1 < self.height).then(|| at + width)];
            for next in neighbours.into_iter().flatten() {
                if !filled[next] && buffer[next] == from {
                    filled[next] = true;
                    stack.push(next);
                }
            }
        }
        let (region_width, region_height) = (right - left + 1, bottom - top + 1);
        let mut pixels = Vec::with_capacity(region_width as usize * region_height as usize);
        for row in top..=bottom {
            for column in left..=right {
                let at = row as usize * width + column as usize;
                pixels.push(if filled[at] { color } else { buffer[at] });
            }
        }
        Some(Some((left, top, region_width, region_height, pixels)))
    }
}
//#endregion 🔖️Input

//#region 🔖️Output
/// 🧩️ What the solve must produce — a size and whether the output torus wraps. The pixels
/// themselves are inferred, never persisted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::SnapshotProjection)]
#[value(rename_all = "camelCase")]
pub struct BitmapOutputSpec {
    pub width: u32,
    pub height: u32,
    pub periodic: bool,
}

impl Default for BitmapOutputSpec {
    fn default() -> Self {
        Self { width: 1, height: 1, periodic: false }
    }
}
//#endregion 🔖️Output

//#region 🔖️Model
/// ⚙️ Overlapping-model parameters. `symmetry` is the classic `1..=8` D4 expansion count: the first
/// `symmetry` elements of `Transform2d::ALL` are applied to every extracted window before
/// deduplication, so `1` learns the sample verbatim and `8` learns it under the full dihedral
/// group. `ground`, when set, is a palette index every bottom-row output cell is forced to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::SnapshotProjection)]
#[value(rename_all = "camelCase")]
pub struct BitmapOverlappingModel {
    pub pattern_size: u32,
    pub symmetry: u32,
    pub periodic_input: bool,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub ground: Option<u32>,
}

impl Default for BitmapOverlappingModel {
    fn default() -> Self {
        Self { pattern_size: 2, symmetry: 1, periodic_input: true, ground: None }
    }
}

/// ⚙️ The inclusive pattern-size window this artifact admits — `N = 1` learns single pixels (no
/// overlap information at all) and `N > 5` explodes the pattern universe past what a bounded
/// inference step budget can compile.
pub const BITMAP_PATTERN_SIZE_RANGE: (u32, u32) = (2, 5);

/// ⚙️ The inclusive D4 expansion count.
pub const BITMAP_SYMMETRY_RANGE: (u32, u32) = (1, 8);
//#endregion 🔖️Model

//#region 🔖️Pinned
/// 📌️ One output cell pre-assigned to a palette colour — a hard domain restriction the solve must
/// respect, never something the solve writes back.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct BitmapPinnedPixel {
    pub x: u32,
    pub y: u32,
    pub color: u32,
}

/// 📌️ The canonical id-key of one pin — pins carry no author-visible id, so the diff machinery
/// keys them by their own coordinates, which is exactly what makes a pin point-invertible.
pub fn pin_key(x: u32, y: u32) -> String {
    format!("{x}:{y}")
}
//#endregion 🔖️Pinned

//#region 🔖️Restricted
/// 🚧️ One palette colour a partially collapsed output cell may still take. A cell with rows takes only those colours; rows are unique and ordered by row, column, then colour.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct BitmapRestrictedPixel {
    pub x: u32,
    pub y: u32,
    pub color: u32,
}

/// 📍️ The address of one output cell.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct BitmapPixel {
    pub x: u32,
    pub y: u32,
}

/// 🚧️ The colours the cell at `(x, y)` is restricted to; empty when it is unrestricted.
pub fn restricted_colors(restricted: &[BitmapRestrictedPixel], x: u32, y: u32) -> impl Iterator<Item = u32> + '_ {
    let start = restricted.partition_point(|row| (row.y, row.x) < (y, x));
    restricted[start..].iter().take_while(move |row| (row.y, row.x) == (y, x)).map(|row| row.color)
}

/// 🚧️ The restriction rows after the cells `cells` take exactly the colours `allowed` names for them; a cell without rows is released.
pub fn restricted_with(restricted: &[BitmapRestrictedPixel], cells: &[BitmapPixel], allowed: &[BitmapRestrictedPixel]) -> Vec<BitmapRestrictedPixel> {
    let addressed: std::collections::BTreeSet<(u32, u32)> = cells.iter().map(|cell| (cell.y, cell.x)).collect();
    let mut next: Vec<BitmapRestrictedPixel> = restricted.iter().filter(|row| !addressed.contains(&(row.y, row.x))).chain(allowed).copied().collect();
    next.sort_unstable_by_key(|row| (row.y, row.x, row.color));
    next
}
//#endregion 🔖️Restricted

//#region 🔖️Solver
/// 🎯️ Which unresolved cell the solver collapses next — the wire twin of the engine's `ObserveHeuristic`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "kebab-case")]
pub enum BitmapHeuristic {
    #[default]
    WeightedEntropy,
    Mrv,
    Scanline,
}

impl BitmapHeuristic {
    pub const ALL: [BitmapHeuristic; 3] = [BitmapHeuristic::WeightedEntropy, BitmapHeuristic::Mrv, BitmapHeuristic::Scanline];

    /// 🔤️ The wire token of this heuristic.
    pub fn label(self) -> &'static str {
        match self {
            BitmapHeuristic::WeightedEntropy => "weighted-entropy",
            BitmapHeuristic::Mrv => "mrv",
            BitmapHeuristic::Scanline => "scanline",
        }
    }

    /// 🔤️ The heuristic a wire token names.
    pub fn parse(token: &str) -> Option<BitmapHeuristic> {
        Self::ALL.into_iter().find(|heuristic| heuristic.label() == token)
    }
}

/// 🎰️ Which restart schedule the solver follows once an attempt spends its backtrack budget — the wire twin of the engine's `RestartSchedule`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ToValue, FromValue, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "kebab-case")]
pub enum BitmapRestartKind {
    #[default]
    Never,
    Fixed,
    Geometric,
    Luby,
}

impl BitmapRestartKind {
    pub const ALL: [BitmapRestartKind; 4] = [BitmapRestartKind::Never, BitmapRestartKind::Fixed, BitmapRestartKind::Geometric, BitmapRestartKind::Luby];

    /// 🔤️ The wire token of this restart kind.
    pub fn label(self) -> &'static str {
        match self {
            BitmapRestartKind::Never => "never",
            BitmapRestartKind::Fixed => "fixed",
            BitmapRestartKind::Geometric => "geometric",
            BitmapRestartKind::Luby => "luby",
        }
    }

    /// 🔤️ The restart kind a wire token names.
    pub fn parse(token: &str) -> Option<BitmapRestartKind> {
        Self::ALL.into_iter().find(|kind| kind.label() == token)
    }
}

/// 🎰️ The restart schedule: `never` carries neither `base` nor `factor`; `fixed` and `luby` carry a `base >= 1` and no
/// `factor`; `geometric` carries a `base >= 1` and a finite `factor > 1`.
#[derive(Clone, Copy, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct BitmapRestart {
    pub kind: BitmapRestartKind,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<u64>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub factor: Option<f64>,
}

/// ⚙️ The persisted solver settings — PERSISTED, authored only via `change-solver`, never ambient: the solve
/// inference's `DepHash` caching is sound only because `compute` is a pure function of snapshot content. The default
/// reproduces the engine's `WfcJobConfig::default()`: weighted entropy, unlimited backtracks, no restarts, one attempt.
#[derive(Clone, Copy, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct BitmapSolver {
    pub heuristic: BitmapHeuristic,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub max_backtracks: Option<u64>,
    pub restart: BitmapRestart,
    pub max_attempts: u32,
}

impl Default for BitmapSolver {
    fn default() -> Self {
        Self { heuristic: BitmapHeuristic::WeightedEntropy, max_backtracks: None, restart: BitmapRestart::default(), max_attempts: 1 }
    }
}

/// 📽️ The solver is one fixed-size copy root of the snapshot projection, exactly like a scalar: it is sealed, immutable and owns no allocation.
unsafe impl semio_framework_value::__private::snapshot_projection::ImmutableRootProjection for BitmapSolver {
    fn root_native_copy() -> Option<semio_framework_value::retained_clone::RetainedCopy<Self>> {
        Some(semio_framework_value::retained_clone::RetainedCopy::new())
    }
    fn root_projection_demand(_: semio_framework_value::RetainedCloneRef<'_, Self>) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        Ok(semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Self>() + std::mem::size_of::<Option<Self>>(), depth: 1, ..Default::default() })
    }
    fn root_projection_work_demand(_: semio_framework_value::RetainedCloneRef<'_, Self>) -> Result<u64, semio_framework_value::ValueError> {
        Ok(1)
    }
    fn project_root_into<'r>(original: semio_framework_value::RetainedCloneRef<'_, Self>, output: &mut Option<Self>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, reply: semio_framework_value::retained_clone::OriginalEffectReply<'r, semio_framework_value::RetainedCloneStep, semio_framework_value::OriginalRetirementFailure>) -> Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'r, semio_framework_value::RetainedCloneStep, semio_framework_value::OriginalRetirementFailure>, semio_framework_value::ValueError> {
        if output.is_some() {
            return Err(semio_framework_value::ValueError::invariant("solver projection output occupied"));
        }
        let demand = Self::root_projection_demand(original)?;
        if effect.remaining_work_units()? < 1 || !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand) {
            return Ok(reply.complete(Ok(semio_framework_value::RetainedCloneStep::Progress(Default::default()))));
        }
        if !effect.performed(1)? {
            return Ok(reply.complete(Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit, "solver projection exceeded Work").into())));
        }
        *output = Some(*original.get());
        Ok(reply.complete(Ok(semio_framework_value::RetainedCloneStep::Complete(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))))
    }
    fn recover_project_root_into<'r>(_: semio_framework_value::RetainedCloneRef<'_, Self>, _: &mut Option<Self>, _: &mut semio_framework_value::RetainedAllocationEffect<'_>, _: semio_framework_value::retained_clone::OriginalEffectReply<'r, semio_framework_value::RetainedCloneStep, semio_framework_value::OriginalRetirementFailure>) -> Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'r, semio_framework_value::RetainedCloneStep, semio_framework_value::OriginalRetirementFailure>, semio_framework_value::ValueError> {
        Err(semio_framework_value::ValueError::invariant("solver projection has no unrecorded callback"))
    }
}

impl BitmapSolver {
    /// 🛡️ Why these settings are refused, `None` when they are admissible: at least one attempt and restart parameters that
    /// match the kind (`fixed`/`luby` a `base >= 1`, `geometric` also a finite `factor > 1`, `never` none).
    pub fn refusal(&self) -> Option<&'static str> {
        if self.max_attempts == 0 {
            return Some("The attempt count must be at least 1.");
        }
        let BitmapRestart { kind, base, factor } = self.restart;
        match kind {
            BitmapRestartKind::Never if base.is_some() || factor.is_some() => Some("The never restart takes no base and no factor."),
            BitmapRestartKind::Fixed | BitmapRestartKind::Luby if base.is_none_or(|base| base == 0) || factor.is_some() => Some("The fixed and luby restarts take a base of at least 1 and no factor."),
            BitmapRestartKind::Geometric if base.is_none_or(|base| base == 0) || factor.is_none_or(|factor| !factor.is_finite() || factor <= 1.0) => Some("The geometric restart takes a base of at least 1 and a finite factor above 1."),
            _ => None,
        }
    }

    /// 🔌️ The ONE mapping from these settings to the engine's job configuration — host inference and interactive fill
    /// both read it, so a cached solve equals the interactive preview. Out-of-range values are clamped like every reader
    /// of this document (`attempts >= 1`, `base >= 1`, `factor > 1`).
    pub fn job_config(&self) -> semio_s_plugin_wfc_engine::job::WfcJobConfig {
        use semio_s_plugin_wfc_engine::job::{ObserveHeuristic, RestartSchedule, WfcJobConfig};
        let base = self.restart.base.unwrap_or(1).max(1);
        let factor = self.restart.factor.filter(|factor| factor.is_finite() && *factor > 1.0).unwrap_or(2.0);
        WfcJobConfig {
            heuristic: match self.heuristic {
                BitmapHeuristic::WeightedEntropy => ObserveHeuristic::WeightedEntropy,
                BitmapHeuristic::Mrv => ObserveHeuristic::Mrv,
                BitmapHeuristic::Scanline => ObserveHeuristic::Scanline,
            },
            max_backtracks: self.max_backtracks,
            restart: match self.restart.kind {
                BitmapRestartKind::Never => RestartSchedule::Never,
                BitmapRestartKind::Fixed => RestartSchedule::Fixed(base),
                BitmapRestartKind::Geometric => RestartSchedule::Geometric { base, factor },
                BitmapRestartKind::Luby => RestartSchedule::Luby(base),
            },
            max_attempts: self.max_attempts.max(1),
            ..WfcJobConfig::default()
        }
    }
}
//#endregion 🔖️Solver

//#region 🔖️Snapshot
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, ArtifactSchema, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::SnapshotProjection)]
#[value(rename_all = "camelCase", by_value_projection)]
#[artifact_schema(id = "s.wfc.bitmap")]
pub struct BitmapSnapshot {
    #[state(artifact)]
    pub schema: String,
    /// 🎲 Deterministic solve seed — PERSISTED, authored only via `change-seed`, never ambient: the
    /// solve inference's `DepHash` caching is sound only because `compute` is a pure function of
    /// snapshot content, seed included.
    #[state(artifact)]
    pub seed: u64,
    #[state(artifact)]
    pub solver: BitmapSolver,
    #[state(artifact)]
    pub input: BitmapInput,
    #[state(artifact)]
    pub output: BitmapOutputSpec,
    #[state(artifact)]
    pub model: BitmapOverlappingModel,
    #[state(artifact)]
    #[value(default)]
    pub pinned: Vec<BitmapPinnedPixel>,
    #[state(artifact)]
    #[value(default)]
    pub restricted: Vec<BitmapRestrictedPixel>,
}

impl Default for BitmapSnapshot {
    fn default() -> Self {
        Self {
            schema: WFC_BITMAP_DOCUMENT_SCHEMA.into(),
            seed: 0,
            solver: BitmapSolver::default(),
            input: BitmapInput::default(),
            output: BitmapOutputSpec::default(),
            model: BitmapOverlappingModel::default(),
            pinned: Vec::new(),
            restricted: Vec::new(),
        }
    }
}

impl BitmapSnapshot {
    /// 🧪️ The shared reference scene the mutation laws and tool laws of every crate start from: a 4 × 3 two-colour
    /// checker, a 6 × 4 output, an `N = 2` model, no pins. Small enough to read in a diff, structured enough that the
    /// overlapping model has real patterns to learn.
    pub fn reference_scene() -> Self {
        Self {
            schema: WFC_BITMAP_DOCUMENT_SCHEMA.into(),
            seed: 7,
            solver: BitmapSolver::default(),
            input: BitmapInput { width: 4, height: 3, palette: vec![BitmapColor::opaque(0, 0, 0), BitmapColor::opaque(255, 255, 255)], pixels: ([0, 1, 1, 0, 1, 0, 0, 1, 0, 1, 1, 0]).to_vec() },
            output: BitmapOutputSpec { width: 6, height: 4, periodic: false },
            model: BitmapOverlappingModel { pattern_size: 2, symmetry: 1, periodic_input: true, ground: None },
            pinned: Vec::new(),
            restricted: Vec::new(),
        }
    }
}
//#endregion 🔖️Snapshot

//#region 🔖️Addressing
pub fn pin_index(snapshot: &BitmapSnapshot, x: u32, y: u32) -> Option<usize> {
    snapshot.pinned.iter().position(|pin| pin.x == x && pin.y == y)
}

/// 📌️ Where a pin at `(x, y)` belongs in the canonical row-major pin order. Pins are kept sorted
/// so `pin-pixel`'s insert and `unpin-pixel`'s remove round-trip at the same index — the
/// "retained rows must be point-invertible" law, which an append-shaped insert violates.
pub fn ordered_pin_index(pinned: &[BitmapPinnedPixel], x: u32, y: u32) -> usize {
    pinned.iter().position(|pin| (pin.y, pin.x) > (y, x)).unwrap_or(pinned.len())
}

/// 🎨️ Every palette index the input pixels, the pins or the restrictions actually reference.
pub fn used_palette_indices(snapshot: &BitmapSnapshot) -> Vec<u32> {
    let mut seen = vec![false; BITMAP_MAX_PALETTE.max(snapshot.input.palette.len())];
    for index in snapshot.input.indices().unwrap_or_default() {
        seen[usize::from(*index)] = true;
    }
    for color in snapshot.pinned.iter().map(|pin| pin.color).chain(snapshot.restricted.iter().map(|row| row.color)) {
        if let Some(slot) = seen.get_mut(color as usize) {
            *slot = true;
        }
    }
    seen.iter().enumerate().filter(|(_, used)| **used).map(|(index, _)| index as u32).collect()
}

/// 🖌️ Reads one rectangular region of palette indices out of a decoded buffer — the shape an
/// inverse `set-input-pixels` carries.
pub fn read_region(buffer: &[u8], buffer_width: u32, buffer_height: u32, x: u32, y: u32, width: u32, height: u32) -> Option<Vec<u8>> {
    if width == 0 || height == 0 || x.saturating_add(width) > buffer_width || y.saturating_add(height) > buffer_height {
        return None;
    }
    let mut out = Vec::with_capacity((width as usize) * (height as usize));
    for row in 0..height as usize {
        let source = ((y as usize + row) * buffer_width as usize) + x as usize;
        out.extend_from_slice(&buffer[source..source + width as usize]);
    }
    Some(out)
}

/// 📐️ Resizes an index buffer, keeping the overlapping top-left region and padding with index `0`.
pub fn resized_buffer(buffer: &[u8], from_width: u32, from_height: u32, to_width: u32, to_height: u32) -> Vec<u8> {
    let mut out = vec![0u8; (to_width as usize) * (to_height as usize)];
    for y in 0..from_height.min(to_height) as usize {
        for x in 0..from_width.min(to_width) as usize {
            out[y * to_width as usize + x] = buffer[y * from_width as usize + x];
        }
    }
    out
}
//#endregion 🔖️Addressing

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests




pub fn write_region(buffer: &mut [u8], buffer_width: u32, buffer_height: u32, x: u32, y: u32, width: u32, height: u32, region: &[u8]) -> bool {
    if width == 0 || height == 0 {
        return false;
    }
    if x.saturating_add(width) > buffer_width || y.saturating_add(height) > buffer_height {
        return false;
    }
    if region.len() != (width as usize) * (height as usize) {
        return false;
    }
    for row in 0..height as usize {
        let destination = ((y as usize + row) * buffer_width as usize) + x as usize;
        buffer[destination..destination + width as usize].copy_from_slice(&region[row * width as usize..(row + 1) * width as usize]);
    }
    true
}

/// 🔑️ The identity of a `BitmapPinnedPixel` inside its list delta.
impl semio_os_kernel::list_delta::Keyed for BitmapPinnedPixel {
    type Key = String;
    fn key(&self) -> String {
        pin_key(self.x, self.y)
    }
}
