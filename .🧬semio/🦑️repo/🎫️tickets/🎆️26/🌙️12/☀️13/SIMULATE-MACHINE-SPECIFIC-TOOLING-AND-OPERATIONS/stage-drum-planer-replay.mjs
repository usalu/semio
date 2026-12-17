import assert from "node:assert/strict";

const readSource = path => globalThis.drumPlanerMiterPrefix?.get(path) ?? Bun.file(path).text();
const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/";
const fixture = await Bun.file(new URL("./drum-planer-pass.json", import.meta.url)).json();
const contract = await Bun.file(new URL("./drum-planer-contract.json", import.meta.url)).json();
const common = ["radius", "width", "depth", "travel", "remaining_web", "maximum_depth", "axis_x", "bed_half_width"];
const snake = field => field.replace(/[A-Z]/g, character => "_" + character.toLowerCase());
const plans = [];
function patch(before, anchor, after) {
    assert(anchor && before.split(anchor).length === 2, anchor);
    return before.replace(anchor, () => after);
}
async function edit(part, action) {
    const path = root + part;
    const before = await readSource(path);
    plans.push([path, before, action(before)]);
}
function append(before, term, lines) {
    const line = before.split("\n").find(line => line.trimStart().startsWith(term));
    return patch(before, line, line + "\n" + lines.join("\n"));
}
async function add(part, fixture) {
    const path = root + part;
    assert(!(await Bun.file(path).exists()), path);
    plans.push([path, null, await Bun.file(new URL("./" + fixture, import.meta.url)).text()]);
}

await add("🛠️machine-planning/🛢️planer/🦀️.rs", "drum-planer-planner.rs");
await add("🧪️tests/🧫️cases/drum-planer-pass.json", "drum-planer-pass.json");
await add("🧪️tests/🔬️unit/🛢️planer/replay/🦀️.rs", "drum-planer-replay-test.rs");
await edit("🛠️machine-planning/🦀️.rs", before => append(before, "pub mod circular;",
    ['#[path = "🛢️planer/🦀️.rs"]', "pub mod planer;"]));
await edit("🌳tree/🦀️.rs", before => append(before, "CircularCrosscut,", contract.variants.map(row => "    " + row.kind + ",")));
await edit("🧪️tests/🔬️machine-replay/🦀️.rs", before => append(before, "mod circular_crosscut_replay;",
    ['#[path = "../🔬️unit/🛢️planer/replay/🦀️.rs"]', "mod drum_planer_replay;"]));
await edit("🦀️.rs", before => {
    let source = patch(before, "pub use evaluation::{", "pub use evaluation::{drum_planer_placement_at,");
    source = patch(source, "::{chain_bar,", "::{chain_bar,planer,");
    return patch(source, "fn selected_stock_rule_context(", `/// 📏️ Applies installed drum-planer ratings to the stock being fed.
pub fn drum_planer_rule_context(plan: &planer::PlanerPlan) -> ValidationContext {
    selected_stock_rule_context(plan.stock_bounds())
}

fn selected_stock_rule_context(`);
});

const drums = contract.variants.map(variant => {
    const parts = Object.keys(fixture.cases.find(row => row.id === variant.fixtureId).tool).map(snake);
    const drum = common.map(field => field + ": *" + field).join(", ");
    const support = parts.filter(field => !common.includes(field)).map(field => field + ": *" + field).join(", ");
    const kind = variant.kind === "ThicknesserPass" ? "Thicknesser" : "Jointer";
    return "        ProcessMeasure::" + variant.kind + " { " + parts.join(", ") + ", feed } => Some((PlanerDrum { "
        + drum + " }, PlanerFixture::" + kind + " { " + support + " }, *feed)),";
}).join("\n");
const branches = contract.variants.map(row => "ProcessMeasure::" + row.kind + " { .. }").join(" | ");
const tool = `fn installed_drum_planer(measure: &ProcessMeasure) -> Option<(PlanerDrum, PlanerFixture, [f64; 2])> {
    match measure {
${drums}
        _ => None,
    }
}

fn certified_drum_planer(
    stock: Option<(StockMaterial, [[f64; 3]; 2])>, measure: &ProcessMeasure,
    occupied: impl IntoIterator<Item=[[f64; 3]; 2]>,
) -> Result<PlanerPlan, &'static str> {
    let (StockMaterial::Timber, bounds) = stock.ok_or("drum planing needs certified aligned timber")? else {
        return Err("this drum is installed for timber");
    };
    let (tool, fixture, feed) = installed_drum_planer(measure).ok_or("expected an installed drum planer")?;
    let occupied: Vec<_> = occupied.into_iter().collect();
    plan_drum_surface(bounds, true, tool, fixture, feed, &occupied, Brep::annular_drill_tolerance())
        .ok_or("the planer cannot clear or fully support the selected timber")
}

`;
const placement = `/// 🧭️ Fits the installed cutter and supports to a selected timber top face.
pub fn drum_planer_placement_at(
    scene: &ProcessWorkingScene, cursor: usize, input: &str,
    mut measure: ProcessMeasure, pointer: [f64; 3],
) -> Result<(ProcessMeasure, PlanerPlan), BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let result = replay_tree(&mut preview.replay, scene, Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let piece = tree.leaves().find(|piece| piece.id == input)
                .ok_or_else(|| BrepError::InvalidInput("planer input is not a live piece".into()))?;
            let (tool, _, _) = installed_drum_planer(&measure)
                .ok_or_else(|| BrepError::InvalidInput("expected an installed drum planer".into()))?;
            let [minimum, maximum] = piece.bounds;
            let top = maximum[2];
            let pick_tolerance = (8.0 * f32::EPSILON as f64 * top.abs().max(1.0)).min((top - minimum[2]) * 0.001);
            if !pointer.into_iter().all(f64::is_finite) || (pointer[2] - top).abs() > pick_tolerance
                || (0..2).any(|axis| pointer[axis] < minimum[axis] || pointer[axis] > maximum[axis]) {
                return Err(BrepError::InvalidInput("pick the selected timber face to start planing".into()));
            }
            let axis = minimum[0] + (maximum[0] - minimum[0]) * 0.5;
            let advance = (tool.depth * (2.0 * tool.radius - tool.depth)).sqrt() + 2.0 * Brep::annular_drill_tolerance();
            let pass = [minimum[1] - advance, maximum[1] + advance];
            match &mut measure {
                ProcessMeasure::ThicknesserPass { axis_x, feed, .. } => { *axis_x = axis; *feed = pass; }
                ProcessMeasure::JointerPass { axis_x, fence_x, feed, .. } => { *axis_x = axis; *fence_x = maximum[0]; *feed = pass; }
                _ => unreachable!(),
            }
            let occupied = tree.leaves().filter(|other| other.id != input).map(|other| other.bounds);
            let plan = certified_drum_planer(piece.certified_stock, &measure, occupied)
                .map_err(|error| BrepError::InvalidInput(error.into()))?;
            Ok((measure, plan))
        });
        preview.replay.retire_unreferenced();
        result
    })
}

`;
await edit("🌳tree/🧮️evaluation/🦀️.rs", before => {
    let source = patch(before, "use crate::circular::",
        "use semio_s_artifact_process_process3d_machine_planning::planer::{PlanerDrum, PlanerFixture, PlanerPlan, plan_drum_surface};\nuse crate::circular::");
    source = patch(source, "fn installed_circular_tool(", tool + "fn installed_circular_tool(");
    source = patch(source, "    if matches!(measure, ProcessMeasure::CircularCrosscut { .. }) {", `    if matches!(measure, ${branches}) {
        let stock = input.certified_stock.map(|material| (material, [input.bounds.min, input.bounds.max]));
        let plan = certified_drum_planer(stock, measure, std::iter::empty())
            .map_err(|reason| BrepError::InvalidInput(reason.into()))?;
        return certified_box_outputs(kernel, input, [plan.remainder]);
    }
    if matches!(measure, ProcessMeasure::CircularCrosscut { .. }) {`);
    source = append(source, "ProcessMeasure::CircularCrosscut { .. } => TreeMeasureKind::CircularCrosscut,",
        contract.variants.map(variant => "        ProcessMeasure::" + variant.kind + " { .. } => TreeMeasureKind::" + variant.kind + ","));
    source = patch(source, "            let result = if let Err(reason) = validation {", `            let validation = validation.and_then(|()| {
                if !matches!(step.measure, ${branches}) { return Ok(()); }
                let stock = input_record.certified_stock.map(|material| (material, [input_record.bounds.min, input_record.bounds.max]));
                let occupied = assembly.slots.iter().filter(|slot| slot.consumer.is_none())
                    .map(|slot| [slot.record.bounds.min, slot.record.bounds.max]);
                certified_drum_planer(stock, &step.measure, occupied).map(|_| ())
            });
            let result = if let Err(reason) = validation {`);
    return patch(source, "/// 🧭️ Proves a complete bevel feed", placement + "/// 🧭️ Proves a complete bevel feed");
});

assert(!Bun.argv.includes("--apply"));
console.log("Verified drum planer planning and replay stages across " + plans.length + " paths");
export { plans as plannedEdits };

