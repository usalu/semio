//! 💡️ Resumable inference results for Bitmap. Completed jobs publish derived answers; pure fields expose cheap authored metrics.
use crate::schema::snapshot::{BitmapSnapshot};
use semio_s_plugin_wfc_engine as engine;

//#region 📦️RetainedPayload



//#endregion 📦️RetainedPayload

//#region 🔖️Identity














//#endregion 🔖️Identity

//#region 🔖️Admission
/// 🚧️ The largest input sample one solve may learn from — 256 × 256 index bytes.
pub(crate) const MAX_BITMAP_INPUT_CELLS: usize = 65_536;
/// 🚧️ The largest output one solve may collapse — 256 × 256 cells, which also bounds the entropy
/// map the commit carries.
pub(crate) const MAX_BITMAP_OUTPUT_CELLS: usize = 65_536;
/// 🚧️ The largest pattern universe extraction may produce before the compatibility table itself
/// becomes the binding cost.
pub(crate) const MAX_BITMAP_PATTERNS: usize = 4_096;
pub(crate) const MAX_BITMAP_PINS: usize = 65_536;
pub(crate) const MAX_BITMAP_OUTPUT_BYTES: usize = 4 << 20;
/// 📝️ How many base64 characters one encode step appends — well under one payload page, so a step
/// never needs a page it cannot admit.
pub(crate) const BITMAP_ENCODE_CHUNK: usize = 8_192;
/// 📏️ The most bytes one entropy value and its separator take.
pub(crate) const ENTROPY_ENTRY_BYTES: usize = 32;
/// 🏎️ The headless adapter is a BATCH driver, not an interactive one: a single fuel unit per session
/// step turns one small collapse into tens of thousands of session round trips (a 6 × 4 output took
/// over a minute that way, measured). A large fuel budget per step keeps every step bounded while
/// letting one call do a whole propagation wave.
pub(crate) const HEADLESS_FUEL_PER_STEP: u64 = 4_096;
/// ⏱️ STRICTLY below `semio_framework_trace::INTERACTIVE_STEP_CEILING_US` (8 000 µs). A session step
/// that aims past the ceiling reports a contract violation on EVERY step, and four consecutive
/// violations quarantine the whole session with `job-session.terminal-fault` — which is what a 50 ms
/// budget did to every live solve in the react shell while the native tests stayed green (a test
/// binary installs no monotonic clock, so it records no violation at all). The budget bounds one step,
/// never the whole collapse: the driver resumes until the job is terminal.
pub(crate) const HEADLESS_STEP_BUDGET_US: u64 = 4_000;
pub(crate) const PARENT_PREVIEW_UNIT_INTERVAL: u64 = 16;
pub(crate) const PARENT_PREVIEW_TIME_INTERVAL_MS: u64 = 16;
//#endregion 🔖️Admission

//#region 🔖️Protocol




/// 🏁 What one solve concludes with: the output bitmap as base64 palette indices (row-major), the
/// satisfiability verdict, and the per-cell prior entropy map.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct BitmapInferenceCommit {
    #[value(with = "semio_framework_value::bytes", serialize_controlled_with = "semio_framework_value::bytes::to_value_controlled")]
    pub pixels: Vec<u8>,
    pub contradiction: bool,
    pub entropy: Vec<f64>,
}

/// 👁️ A running solve: the commit shape with a mask of the pixels decided so far; every other pixel is zero and means nothing.
#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue)]
#[value(rename_all = "camelCase")]
pub struct BitmapInferencePartial {
    #[value(with = "semio_framework_value::bytes", serialize_controlled_with = "semio_framework_value::bytes::to_value_controlled")]
    pub pixels: Vec<u8>,
    pub contradiction: bool,
    pub entropy: Vec<f64>,
    #[value(with = "semio_framework_value::bytes", serialize_controlled_with = "semio_framework_value::bytes::to_value_controlled")]
    pub decided: Vec<u8>,
}




//#endregion 🔖️Protocol

//#region 🔖️Compile
/// 🔄️ The classic `1..=8` overlapping-model symmetry count: the first `count` elements of D4 listed
/// as the reference implementation lists them — rotations and reflections ALTERNATING, `e, m, r,
/// rm, r², r²m, r³, r³m` — not `Transform2d::ALL`'s rotations-then-reflections order. The
/// difference is load-bearing at every count below eight: the alternating order makes `2` a MIRROR
/// (identity plus a horizontal flip), which is what an author reaching for "2" means, while the
/// declaration order would make it identity plus a quarter turn and stand a meadow on its side.
/// `1` learns the sample verbatim and `8` is the full dihedral group either way.
pub const BITMAP_SYMMETRY_ORDER: [engine::symmetry::Transform2d; 8] = [
    engine::symmetry::Transform2d::Identity,
    engine::symmetry::Transform2d::FlipH,
    engine::symmetry::Transform2d::Rot90,
    engine::symmetry::Transform2d::FlipDiag,
    engine::symmetry::Transform2d::Rot180,
    engine::symmetry::Transform2d::FlipV,
    engine::symmetry::Transform2d::Rot270,
    engine::symmetry::Transform2d::FlipAntiDiag,
];

pub fn symmetry_group(count: u32) -> engine::symmetry::SymmetryGroup2d {
    let take = (count.clamp(1, 8)) as usize;
    engine::symmetry::SymmetryGroup2d::Custom(BITMAP_SYMMETRY_ORDER[..take].to_vec())
}

/// 🗺️ The four relation ids `extract_2d` declares, in `Stencil2d::VonNeumann.offsets()` order.
/// `extract_2d` builds its model on a FRESH `ModelBuilder` and calls `declare_stencil_relations`
/// before anything else, so the relations it registers are exactly `0..4` in that order — the
/// coupling this function makes explicit instead of leaving implicit at the topology call site.
pub(crate) fn stencil_relations() -> Vec<engine::ids::RelationId> {
    (0..4).map(engine::ids::RelationId::from_index).collect()
}















#[path = "🧮️board/🦀️.rs"]
mod board;
pub use board::*;

//#region 🔖️Constraints
/// 🚧️ Why an output cell is constrained; the refusal of an unsatisfiable constraint names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum BitmapConstraintSource {
    Pin,
    Restriction,
    Ground,
}

/// 🚧️ One output cell (row-major) and the palette colours it may take.
#[derive(Clone, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct BitmapCellConstraint {
    pub cell: usize,
    pub source: BitmapConstraintSource,
    pub colors: Vec<u32>,
}

/// 🚧️ Every constrained output cell, ascending: a pin allows its colour, a restriction its colour set, both together their intersection, and the ground colour fills the bottom-row cells neither names.
pub fn bitmap_cell_constraints(snapshot: &BitmapSnapshot) -> Result<Vec<BitmapCellConstraint>, String> {
    let (width, height) = (snapshot.output.width as usize, snapshot.output.height as usize);
    let mut cells: std::collections::BTreeMap<usize, BitmapCellConstraint> = std::collections::BTreeMap::new();
    for row in &snapshot.restricted {
        if row.x >= snapshot.output.width || row.y >= snapshot.output.height {
            return Err("wfc.bitmap.inference.restriction-outside-output".into());
        }
        let cell = row.y as usize * width + row.x as usize;
        cells.entry(cell).or_insert_with(|| BitmapCellConstraint { cell, source: BitmapConstraintSource::Restriction, colors: Vec::new() }).colors.push(row.color);
    }
    for pin in &snapshot.pinned {
        if pin.x >= snapshot.output.width || pin.y >= snapshot.output.height {
            return Err("wfc.bitmap.inference.pin-outside-output".into());
        }
        let cell = pin.y as usize * width + pin.x as usize;
        let colors = if cells.get(&cell).is_none_or(|prior| prior.colors.contains(&pin.color)) { vec![pin.color] } else { Vec::new() };
        cells.insert(cell, BitmapCellConstraint { cell, source: BitmapConstraintSource::Pin, colors });
    }
    if let Some(ground) = snapshot.model.ground {
        for x in 0..width {
            let cell = height.saturating_sub(1) * width + x;
            cells.entry(cell).or_insert_with(|| BitmapCellConstraint { cell, source: BitmapConstraintSource::Ground, colors: vec![ground] });
        }
    }
    Ok(cells.into_values().collect())
}

/// 🎨️ For every palette index the patterns anchored on it.
pub fn bitmap_anchor_masks(model: &engine::model::CompiledModel, decoder: &engine::extract::PatternDecoder2d, colors: usize) -> Vec<engine::bitset::PatternSet> {
    let mut masks = vec![engine::bitset::PatternSet::new_empty(model.pattern_count()); colors];
    for index in 0..model.pattern_count() {
        let pattern = engine::ids::PatternId::from_index(index);
        if let Some(mask) = masks.get_mut(decoder.anchor_tile(pattern).get() as usize) {
            mask.set(pattern, true);
        }
    }
    masks
}

/// 🚧️ Narrows one cell's initial domain to every pattern anchored on one of its allowed colours. A constraint no pattern can satisfy is refused by its source's name; an empty intersection stays empty, which the solve reports as a contradiction.
pub fn apply_bitmap_constraint(domains: &mut [engine::bitset::PatternSet], masks: &[engine::bitset::PatternSet], constraint: &BitmapCellConstraint) -> Result<(), String> {
    let Some(domain) = domains.get_mut(constraint.cell) else { return Err("wfc.bitmap.inference.pin-outside-output".into()) };
    let mut allowed = engine::bitset::PatternSet::new_empty(domain.len());
    for &color in &constraint.colors {
        if let Some(mask) = masks.get(color as usize) {
            allowed.or_with(mask);
        }
    }
    if allowed.is_all_zero() && !constraint.colors.is_empty() {
        return Err(match constraint.source {
            BitmapConstraintSource::Pin => "wfc.bitmap.inference.unreachable-pin",
            BitmapConstraintSource::Restriction => "wfc.bitmap.inference.unreachable-restriction",
            BitmapConstraintSource::Ground => "wfc.bitmap.inference.unreachable-ground",
        }
        .into());
    }
    domain.and_with(&allowed);
    Ok(())
}
//#endregion 🔖️Constraints

/// 🧱 Compiled overlapping collapse ready for an interactive `WfcJob` — shared by the headless
/// oracle and the fill tool run so both drive the same model, topology, constraints and decoder.
pub struct BitmapCollapseParts {
    pub model: engine::model::CompiledModel,
    pub topology: engine::grid2d::Grid2dTopology,
    pub domains: Option<Vec<engine::bitset::PatternSet>>,
    pub decoder: engine::extract::PatternDecoder2d,
}

/// 🧱 Learn patterns, build the output grid and apply pins, restrictions and ground for one snapshot.
pub fn compile_bitmap_collapse(snapshot: &BitmapSnapshot) -> Result<BitmapCollapseParts, String> {
    let input_cells = (snapshot.input.width as usize).saturating_mul(snapshot.input.height as usize);
    let output_cells = (snapshot.output.width as usize).saturating_mul(snapshot.output.height as usize);
    if input_cells == 0 || output_cells == 0 || input_cells > MAX_BITMAP_INPUT_CELLS || output_cells > MAX_BITMAP_OUTPUT_CELLS || snapshot.pinned.len() > MAX_BITMAP_PINS || snapshot.input.palette.is_empty() {
        return Err("wfc.bitmap.inference.admission-exceeded".into());
    }
    let indices = snapshot.input.indices().ok_or("wfc.bitmap.inference.malformed-input")?;
    if indices.iter().any(|index| usize::from(*index) >= snapshot.input.palette.len()) {
        return Err("wfc.bitmap.inference.unknown-palette-index".into());
    }
    let tiles = indices.iter().map(|index| engine::ids::TileId(u32::from(*index))).collect();
    let sample = engine::extract::Sample2d::new(snapshot.input.width as usize, snapshot.input.height as usize, tiles);
    let config = engine::extract::Extract2dConfig { window: snapshot.model.pattern_size.max(1) as usize, periodic_input: snapshot.model.periodic_input, symmetry: symmetry_group(snapshot.model.symmetry) };
    let extracted = engine::extract::extract_2d(&[sample], &config).map_err(|error| format!("{error:?}"))?;
    if extracted.model.pattern_count() > MAX_BITMAP_PATTERNS {
        return Err("wfc.bitmap.inference.pattern-universe-exceeded".into());
    }
    let decoder = extracted.decoder.clone();
    let boundary = if snapshot.output.periodic { engine::grid2d::Boundary::Wrap } else { engine::grid2d::Boundary::Open };
    let topology = engine::grid2d::Grid2dTopology::new(snapshot.output.width as usize, snapshot.output.height as usize, &engine::grid2d::Stencil2d::VonNeumann, stencil_relations(), boundary, boundary, None).map_err(|error| format!("{error:?}"))?;
    let constraints = bitmap_cell_constraints(snapshot)?;
    let domains = if constraints.is_empty() {
        None
    } else {
        let masks = bitmap_anchor_masks(&extracted.model, &decoder, snapshot.input.palette.len());
        let mut domains = vec![engine::bitset::PatternSet::new_full(extracted.model.pattern_count()); output_cells];
        for constraint in &constraints {
            apply_bitmap_constraint(&mut domains, &masks, constraint)?;
        }
        Some(domains)
    };
    Ok(BitmapCollapseParts { model: extracted.model, topology, domains, decoder })
}
//#endregion 🔖️Compile

//#region 🔖️Solve





//#endregion 🔖️Solve

//#region 🔖️Contradiction



//#endregion 🔖️Contradiction

//#region 🔖️Entropy
/// 🎲 The per-cell PRIOR entropy map, keyed by the cell's row-major index — the same vector the
/// cold-job commit carries, exposed as an ordinary `InferredField` for callers that want it without
/// running a full collapse.
pub struct BitmapEntropy;



/// 🎲 The whole-universe Shannon entropy of the extracted pattern weight distribution — the value
/// every unfixed cell carries before propagation narrows anything.
pub fn pattern_universe_entropy(snapshot: &BitmapSnapshot) -> f64 {
    let Some(indices) = snapshot.input.indices() else { return 0.0 };
    let tiles = indices.iter().map(|index| engine::ids::TileId(u32::from(*index))).collect();
    let sample = engine::extract::Sample2d::new(snapshot.input.width as usize, snapshot.input.height as usize, tiles);
    let config = engine::extract::Extract2dConfig { window: snapshot.model.pattern_size.max(1) as usize, periodic_input: snapshot.model.periodic_input, symmetry: symmetry_group(snapshot.model.symmetry) };
    let Ok(extracted) = engine::extract::extract_2d(&[sample], &config) else { return 0.0 };
    compiled_pattern_entropy(&extracted.model)
}

/// 📊 The weighted entropy of one cell's domain in nats; a decided or empty domain has none.
pub fn domain_entropy(model: &engine::model::CompiledModel, domain: &engine::bitset::PatternSet) -> f64 {
    let weights = model.weights();
    let total: f64 = domain.iter_ones().map(|pattern| weights.w(pattern)).sum();
    if total <= 0.0 || domain.count_ones() < 2 { return 0.0; }
    domain.iter_ones().map(|pattern| weights.w(pattern) / total).filter(|share| *share > 0.0).fold(0.0, |entropy, share| entropy - share * share.ln())
}

/// 📊 Computes prior entropy from the weights of the already extracted patterns.
pub(crate) fn compiled_pattern_entropy(model: &engine::model::CompiledModel) -> f64 {
    let weights = model.weights();
    let pattern_weights = (0..model.pattern_count())
        .map(|index| weights.w(engine::ids::PatternId::from_index(index)));
    let total = pattern_weights.clone().sum::<f64>();
    if total <= 0.0 { return 0.0; }
    pattern_weights.map(|weight| weight / total).filter(|share| *share > 0.0)
        .fold(0.0, |entropy, share| entropy - share * share.ln())
}
//#endregion 🔖️Entropy

//#region 🧪️Tests

//#endregion 🧪️Tests
