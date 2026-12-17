import assert from "node:assert/strict";

const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/";
const fixture = await Bun.file(new URL("./handheld-circular-crosscut.json", import.meta.url)).json();
const fields = Object.keys(fixture.cases[0].settings).map(field => field.replace(/[A-Z]/g, letter => "_" + letter.toLowerCase()));
const names = fields.join(", ");
const planned = [];
function patch(before, anchor, after) {
    assert(anchor && before.split(anchor).length === 2, anchor);
    return before.replace(anchor, () => after);
}
async function edit(part, action) {
    const path = root + part;
    const before = await Bun.file(path).text();
    planned.push([path, before, action(before)]);
}
function append(before, term, after) {
    const line = before.split("\n").find(line => line.trimStart().startsWith(term));
    return patch(before, line, line + "\n" + after);
}
async function add(part, fixture, extra = "") {
    const path = root + part;
    assert(!(await Bun.file(path).exists()), path);
    planned.push([path, null, await Bun.file(new URL("./" + fixture, import.meta.url)).text() + extra]);
}

await add("🛠️machine-planning/🪚️circular/🦀️.rs", "handheld-circular-planner.rs",
    '\n#[path = "🧱️boundary/🦀️.rs"]\nmod boundary;\npub use boundary::circular_crosscut_remainders;\n');
await add("🛠️machine-planning/🪚️circular/🧱️boundary/🦀️.rs", "handheld-circular-boundary.rs");
await add("🧪️tests/🧫️cases/handheld-circular-crosscut.json", "handheld-circular-crosscut.json");
await add("🧪️tests/🔬️unit/🪚️circular-crosscut/replay/🦀️.rs", "handheld-circular-replay-test.rs");
await edit("🛠️machine-planning/🦀️.rs", before => append(before, "pub mod cold_saw;", '#[path = "🪚️circular/🦀️.rs"]\npub mod circular;'));
await edit("🌳tree/🦀️.rs", before => append(before, "ColdSawCrosscut,", "    CircularCrosscut,"));
await edit("🧪️tests/🔬️unit/🦀️.rs", before => append(before, "mod cold_saw_replay;", '#[path = "🪚️circular-crosscut/replay/🦀️.rs"]\nmod circular_crosscut_replay;'));
await edit("🦀️.rs", before => {
    let source = patch(before, "::{chain_bar,", "::{chain_bar,circular,");
    source = patch(source, "pub use evaluation::{", "pub use evaluation::{circular_crosscut_placement_at,");
    return patch(source, "fn selected_stock_rule_context(", `/// 📏️ Applies installed circular-saw ratings to the selected timber.
pub fn circular_crosscut_rule_context(plan: &circular::CircularPlan) -> ValidationContext {
    selected_stock_rule_context(plan.stock_bounds())
}

fn selected_stock_rule_context(`);
});

const tool = `fn installed_circular_tool(measure: &ProcessMeasure) -> Option<(CircularTool, CircularPass)> {
    let ProcessMeasure::CircularCrosscut { ${names}, station, feed } = measure else { return None };
    Some((CircularTool { ${fields.map(field => field + ": *" + field).join(", ")} }, CircularPass { station: *station, feed: *feed }))
}

fn certified_circular_crosscut(
    stock: Option<(StockMaterial, [[f64; 3]; 2])>, measure: &ProcessMeasure,
    occupied: impl IntoIterator<Item=[[f64; 3]; 2]>,
) -> Result<CircularPlan, &'static str> {
    let (StockMaterial::Timber, bounds) = stock.ok_or("circular cut needs certified aligned timber")? else {
        return Err("the portable blade is installed for timber");
    };
    let (tool, pass) = installed_circular_tool(measure).ok_or("expected an installed portable circular saw")?;
    let occupied: Vec<_> = occupied.into_iter().collect();
    plan_circular_crosscut(bounds, true, tool, pass, &occupied, Brep::annular_drill_tolerance())
        .ok_or("the saw does not clear the stock, blade opening, or adjacent members")
}

`;
const placement = `/// 🧭️ Proves a complete bevel feed after the operator chooses a top-face station.
pub fn circular_crosscut_placement_at(
    scene: &ProcessWorkingScene, cursor: usize, input: &str,
    mut measure: ProcessMeasure, pointer: [f64; 3],
) -> Result<(ProcessMeasure, CircularPlan), BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let result = replay_tree(&mut preview.replay, scene, Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let piece = tree.leaves().find(|piece| piece.id == input)
                .ok_or_else(|| BrepError::InvalidInput("circular-saw input is not a live piece".into()))?;
            let (tool, _) = installed_circular_tool(&measure)
                .ok_or_else(|| BrepError::InvalidInput("expected an installed portable circular saw".into()))?;
            let [minimum, maximum] = piece.bounds;
            let top = maximum[2];
            let pick_tolerance = (8.0 * f32::EPSILON as f64 * top.abs().max(1.0)).min((top - minimum[2]) * 0.001);
            if !pointer.into_iter().all(f64::is_finite) || (pointer[2] - top).abs() > pick_tolerance
                || pointer[1] < minimum[1] || pointer[1] > maximum[1] {
                return Err(BrepError::InvalidInput("pick a crosscut station on the selected top face".into()));
            }
            let ProcessMeasure::CircularCrosscut { station, feed, .. } = &mut measure else { unreachable!() };
            let approach = circular_approach(tool) + 2.0 * Brep::annular_drill_tolerance();
            *station = pointer[0];
            *feed = [minimum[1] - approach, maximum[1] + approach];
            let occupied = tree.leaves().filter(|other| other.id != input).map(|other| other.bounds);
            let plan = certified_circular_crosscut(piece.certified_stock, &measure, occupied)
                .map_err(|error| BrepError::InvalidInput(error.into()))?;
            Ok((measure, plan))
        });
        preview.replay.retire_unreferenced();
        result
    })
}

`;
const outputs = `fn circular_crosscut_outputs(
    kernel: &mut Brep, input: &PieceRecord, plan: &CircularPlan,
) -> Result<StepResult, BrepError> {
    let [[_, near, _], [_, far, _]] = plan.stock_bounds();
    if plan.blade_axis[2] == 0.0 {
        let boxes = plan.sections.map(|section| {
            [[section[0][0], near, section[0][1]], [section[2][0], far, section[2][1]]]
        });
        return certified_box_outputs(kernel, input, boxes);
    }
    let handles = circular_crosscut_remainders(kernel, plan, [near, far])?;
    let result = (|| {
        let outputs = handles.iter().map(|handle| record_of(kernel, handle.clone(), input.material))
            .collect::<Result<Vec<_>, _>>()?;
        let expected = input.volume - plan.removed_volume;
        let actual: f64 = outputs.iter().map(|piece| piece.volume).sum();
        if (actual - expected).abs() > 1e-8 * input.volume.max(1.0) {
            return Err(BrepError::Operation("the bevel remainder volume differs from the certified sections".into()));
        }
        Ok(StepResult { outputs, component: None, failure: None })
    })();
    if result.is_err() {
        for handle in handles { kernel.dispose_sync(&handle); }
    }
    result
}

`;
await edit("🌳tree/🧮️evaluation/🦀️.rs", before => {
    let source = patch(before, "use crate::diamond_wire::",
        "use crate::circular::{CircularPass, CircularPlan, CircularTool, circular_approach, circular_crosscut_remainders, plan_circular_crosscut};\nuse crate::diamond_wire::");
    source = patch(source, "fn certified_diamond_wire(", tool + "fn certified_diamond_wire(");
    source = patch(source, "fn run_step(", outputs + "fn run_step(");
    source = patch(source, "    if matches!(measure, ProcessMeasure::DiamondWireCrosscut { .. }) {", `    if matches!(measure, ProcessMeasure::CircularCrosscut { .. }) {
        let stock = input.certified_stock.map(|material| (material, [input.bounds.min, input.bounds.max]));
        let plan = certified_circular_crosscut(stock, measure, std::iter::empty())
            .map_err(|reason| BrepError::InvalidInput(reason.into()))?;
        return circular_crosscut_outputs(kernel, input, &plan);
    }
    if matches!(measure, ProcessMeasure::DiamondWireCrosscut { .. }) {`);
    source = append(source, "ProcessMeasure::ColdSawCrosscut { .. } => TreeMeasureKind::ColdSawCrosscut,",
        "        ProcessMeasure::CircularCrosscut { .. } => TreeMeasureKind::CircularCrosscut,");
    source = patch(source, "            let result = if let Err(reason) = validation {", `            let validation = validation.and_then(|()| {
                if !matches!(step.measure, ProcessMeasure::CircularCrosscut { .. }) { return Ok(()); }
                let stock = input_record.certified_stock.map(|material| (material, [input_record.bounds.min, input_record.bounds.max]));
                let occupied = assembly.slots.iter().filter(|slot| slot.consumer.is_none())
                    .map(|slot| [slot.record.bounds.min, slot.record.bounds.max]);
                certified_circular_crosscut(stock, &step.measure, occupied).map(|_| ())
            });
            let result = if let Err(reason) = validation {`);
    return patch(source, "/// 📏️ Fits the installed horizontal band", placement + "/// 📏️ Fits the installed horizontal band");
});

assert(!Bun.argv.includes("--apply"));
console.log("Verified portable circular-saw planning and replay stages across " + planned.length + " paths");
export { planned as plannedEdits };

