import assert from "node:assert/strict";

const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/";
const subset = root + "🏅️standards/🔖️1/🪆️subsets/✳️any/";
const schema = subset + "🧬️schema/";
const inference = schema + "💡️inferences/";
const contract = await Bun.file(new URL("./diamond-wire-contract.json", import.meta.url)).json();
const fields = contract.positiveLengthFields.map(field => field.replace(/[A-Z]/g, letter => "_" + letter.toLowerCase()));
const names = fields.join(", ");
const declaration = type => fields.map(field => field + ": " + type).join(", ");
const target = "DiamondWireCrosscut";
const planned = [];
function patch(before, anchor, after) {
    assert(anchor && before.split(anchor).length === 2, anchor);
    return before.replace(anchor, () => after);
}
async function edit(path, action) {
    const before = await Bun.file(path).text();
    planned.push([path, before, action(before)]);
}
function append(before, term, after) {
    const line = before.split("\n").find(line => line.trimStart().startsWith(term));
    return patch(before, line, line + "\n" + after);
}
async function newFile(path, name) {
    assert(!(await Bun.file(path).exists()), path);
    planned.push([path, null, await Bun.file(new URL("./" + name, import.meta.url)).text()]);
}

await edit(schema + "📸️snapshot/📐️document-records/🦀️.rs", before => {
    let source = append(before, "ChainBarCrosscut { family:ChainBarFamily, kerf:f64",
        "    /// 💎️ Separates certified concrete with a descending tangent-continuous wire.\n"
        + "    " + target + " { " + declaration("f64") + ", drive_housing: [f64; 3], station: f64 },");
    source = append(source, "ProcessMeasure::ChainBarCrosscut { .. } => \"chainBarCrosscut\"",
        '            ProcessMeasure::' + target + ' { .. } => "' + contract.slug + '",');
    return patch(source, " | ProcessMeasure::ChainBarCrosscut { .. }", " | ProcessMeasure::ChainBarCrosscut { .. } | ProcessMeasure::" + target + " { .. }");
});
await edit(schema + "📸️snapshot/🪚️machines-and-catalogs/🦀️.rs", before => {
    let source = append(before, "ChainBarCrosscut,", "    " + target + ",");
    source = append(source, "ChainBarCrosscut { family:ChainBarFamily, kerf:String",
        "    /// 💠️ Installed wire, pitch circles, guides, drive, and support bindings.\n"
        + "    " + target + " { " + declaration("String") + ", drive_housing: [String; 3] },");
    const lengths = fields.map(field => "(" + field + ", Length)").join(", ");
    source = append(source, "Self::ChainBarCrosscut {",
        "            Self::" + target + " { " + names + ", drive_housing } => vec![" + lengths
        + ", (&drive_housing[0], Length), (&drive_housing[1], Length), (&drive_housing[2], Length)],");
    return append(source, "MeasureRecipe::ChainBarCrosscut { .. } => MeasureKind::ChainBarCrosscut",
        "            MeasureRecipe::" + target + " { .. } => MeasureKind::" + target + ",");
});
await edit(root + "🔨️modules/🏠️host/🧰️owned/📏️envelope/🦀️.rs", before => {
    const source = patch(before, " | ProcessMeasure::ChainBarCrosscut { .. }", " | ProcessMeasure::ChainBarCrosscut { .. } | ProcessMeasure::" + target + " { .. }");
    return append(source, "MeasureRecipe::ChainBarCrosscut {",
        "        MeasureRecipe::" + target + " { " + names + ", drive_housing } => return [" + names
        + ", &drive_housing[0], &drive_housing[1], &drive_housing[2]].iter().try_fold(0usize, |bytes, part| Ok(bytes.saturating_add(process3d_text_bytes(part)?))),");
});
await edit(inference + "🦀️.rs", before => {
    let source = patch(before, "::{chain_bar,dado,horizontal_band,plunge_groove};", "::{chain_bar,dado,diamond_wire,horizontal_band,plunge_groove};");
    source = patch(source, "pub use evaluation::{chain_crosscut_placement_at,", "pub use evaluation::{chain_crosscut_placement_at,diamond_wire_placement_at,");
    source = patch(source, "fn selected_stock_rule_context(", `/// 📏️ Applies installed diamond-wire ratings to the certified blank.
pub fn diamond_wire_rule_context(plan: &diamond_wire::DiamondWirePlan) -> ValidationContext {
    selected_stock_rule_context([plan.pieces[0][0], plan.pieces[1][1]])
}

fn selected_stock_rule_context(`);
    source = append(source, "MeasureRecipe::ChainBarCrosscut {", "        MeasureRecipe::" + target + " { " + names
        + ", drive_housing } => ProcessMeasure::" + target + " { " + fields.map(field => field + ": value(" + field + ")").join(", ")
        + ", drive_housing: drive_housing.each_ref().map(|id| value(id)), station: 0.0 },");
    const branch = "ProcessMeasure::ChainBarCrosscut { .. }";
    assert.equal(source.split(branch).length, 4);
    return source.replaceAll(branch, branch + " | ProcessMeasure::" + target + " { .. }");
});
await edit(inference + "🛠️machine-planning/🦀️.rs", before => append(before, "pub mod chain_bar;",
    '#[path = "💎️diamond-wire/🦀️.rs"]\npub mod diamond_wire;'));
await edit(inference + "🌳tree/🦀️.rs", before => append(before, "ChainBarCrosscut,", "    " + target + ","));
await edit(inference + "🧪️tests/🔬️unit/🦀️.rs", before => append(before, "mod chain_bar_replay;",
    '#[path = "💎️diamond-wire/replay/🦀️.rs"]\nmod diamond_wire_replay;'));
await newFile(inference + "🛠️machine-planning/💎️diamond-wire/🦀️.rs", "diamond-wire-planner.rs");
await newFile(inference + "🧪️tests/🧫️cases/diamond-wire-square-cut.json", "diamond-wire-square-cut.json");
await newFile(inference + "🧪️tests/🔬️unit/💎️diamond-wire/replay/🦀️.rs", "diamond-wire-replay-test.rs");

const certify = `fn certified_diamond_wire(
    stock: Option<(StockMaterial, [[f64; 3]; 2])>, measure: &ProcessMeasure,
    occupied: impl IntoIterator<Item=[[f64; 3]; 2]>,
) -> Result<DiamondWirePlan, &'static str> {
    let ProcessMeasure::DiamondWireCrosscut {
        wire_diameter, wire_span, max_section, guide_offset, return_offset, approach_clearance, exit_clearance,
        guide_pitch_radius, drive_pitch_radius, guide_width, drive_width, side_clearance, rail_half_width,
        drive_housing, station,
    } = measure else {
        return Err("expected an installed diamond wire");
    };
    let (StockMaterial::Concrete, bounds) = stock.ok_or("diamond wire requires certified aligned concrete")? else {
        return Err("the installed diamond wire requires cured concrete");
    };
    let [min, max] = bounds;
    if [guide_offset, return_offset, approach_clearance, exit_clearance].into_iter().any(|value| !value.is_finite() || *value <= 0.0) {
        return Err("diamond-wire offsets and vertical clearances must be finite and positive");
    }
    let rig = DiamondWireRig {
        wire_diameter: *wire_diameter, wire_span: *wire_span, max_section: *max_section, station: *station,
        guide_y: [min[1] - guide_offset, max[1] + guide_offset], return_x: max[0] + return_offset,
        guide_pitch_radius: *guide_pitch_radius, drive_pitch_radius: *drive_pitch_radius, guide_width: *guide_width,
        drive_width: *drive_width, drive_housing: *drive_housing, side_clearance: *side_clearance,
        approach_z: max[2] + approach_clearance, finish_z: min[2] - exit_clearance, rail_half_width: *rail_half_width,
    };
    let occupied: Vec<_> = occupied.into_iter().collect();
    plan_diamond_wire(bounds, true, rig, &occupied, Brep::annular_drill_tolerance())
        .ok_or("the diamond wire does not clear the stock, carriage, or neighboring members")
}

`;
const placement = `/// 🧭️ Fits the aligned wire fixture to a top-face station on selected cured concrete.
pub fn diamond_wire_placement_at(
    scene: &ProcessWorkingScene, cursor: usize, input: &str,
    mut measure: ProcessMeasure, pointer: [f64; 3],
) -> Result<(ProcessMeasure, DiamondWirePlan), BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let result = replay_tree(&mut preview.replay, scene, Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let piece = tree.leaves().find(|piece| piece.id == input)
                .ok_or_else(|| BrepError::InvalidInput("diamond-wire input is not a live piece".into()))?;
            let ProcessMeasure::DiamondWireCrosscut { station, .. } = &mut measure else {
                return Err(BrepError::InvalidInput("expected an installed diamond wire".into()));
            };
            let [minimum, maximum] = piece.bounds;
            let top = maximum[2];
            let pick_tolerance = (8.0 * f32::EPSILON as f64 * top.abs().max(1.0)).min((top - minimum[2]) * 0.001);
            if !pointer.into_iter().all(f64::is_finite) || (pointer[2] - top).abs() > pick_tolerance
                || pointer[1] < minimum[1] || pointer[1] > maximum[1] {
                return Err(BrepError::InvalidInput("pick a diamond-wire station on the selected top face".into()));
            }
            *station = pointer[0];
            let occupied = tree.leaves().filter(|other| other.id != input).map(|other| other.bounds);
            let plan = certified_diamond_wire(piece.certified_stock, &measure, occupied)
                .map_err(|error| BrepError::InvalidInput(error.into()))?;
            Ok((measure, plan))
        });
        preview.replay.retire_unreferenced();
        result
    })
}

`;
await edit(inference + "🌳tree/🧮️evaluation/🦀️.rs", before => {
    let source = patch(before, "use crate::horizontal_band::", "use crate::diamond_wire::{DiamondWirePlan, DiamondWireRig, plan_diamond_wire};\nuse crate::horizontal_band::");
    source = patch(source, "fn certified_chain_crosscut(", certify + "fn certified_chain_crosscut(");
    source = patch(source, "    if matches!(measure,ProcessMeasure::ChainBarCrosscut { .. }) {", `    if matches!(measure, ProcessMeasure::DiamondWireCrosscut { .. }) {
        let stock = input.certified_stock.map(|material| (material, [input.bounds.min, input.bounds.max]));
        let plan = certified_diamond_wire(stock, measure, std::iter::empty())
            .map_err(|reason| BrepError::InvalidInput(reason.into()))?;
        return certified_box_outputs(kernel, input, plan.pieces);
    }
    if matches!(measure,ProcessMeasure::ChainBarCrosscut { .. }) {`);
    source = append(source, "ProcessMeasure::ChainBarCrosscut { .. } => TreeMeasureKind::ChainBarCrosscut,",
        "        ProcessMeasure::DiamondWireCrosscut { .. } => TreeMeasureKind::DiamondWireCrosscut,");
    source = patch(source, "            let result = if let Err(reason) = validation {", `            let validation = validation.and_then(|()| {
                if !matches!(step.measure, ProcessMeasure::DiamondWireCrosscut { .. }) { return Ok(()); }
                let stock = input_record.certified_stock.map(|material| (material, [input_record.bounds.min, input_record.bounds.max]));
                let occupied = assembly.slots.iter().filter(|slot| slot.consumer.is_none())
                    .map(|slot| [slot.record.bounds.min, slot.record.bounds.max]);
                certified_diamond_wire(stock, &step.measure, occupied).map(|_| ())
            });
            let result = if let Err(reason) = validation {`);
    return patch(source, "/// 📏️ Fits the installed horizontal band", placement + "/// 📏️ Fits the installed horizontal band");
});

assert(!Bun.argv.includes("--apply"));
export const plannedEdits = planned;
console.log("Verified diamond-wire record and replay staging across " + planned.length + " paths");

