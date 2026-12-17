import assert from "node:assert/strict";

const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/";
const inference = root + "🧬️schema/💡️inferences/";
const fixture = await Bun.file(new URL("./pocket-hole-jig.json", import.meta.url)).json();
const input = fixture.cases.find(row => row.id === "nominal");
const settings = Object.keys(input.tool).map(field => field.replace(/[A-Z]/g, c => "_" + c.toLowerCase()));
const edits = [];
const read = path => globalThis.pocketJigPrefix?.get(path) ?? Bun.file(path).text();
function patch(source, anchor, after) {
    assert(anchor && source.split(anchor).length === 2, anchor);
    return source.replace(anchor, () => after);
}
async function edit(path, action) {
    const before = await read(path);
    edits.push([path, before, action(before)]);
}
async function add(path, ticketFile) {
    assert(!await Bun.file(path).exists(), path);
    edits.push([path, null, await Bun.file(new URL("./" + ticketFile, import.meta.url)).text()]);
}

await add(inference + "🛠️machine-planning/🪛️pocket-jig/🦀️.rs", "pocket-hole-jig-planner.rs");
await add(inference + "🌳tree/🪛️pocket-jig-boundary/🦀️.rs", "pocket-hole-jig-remainder.rs");
await add(inference + "🧪️tests/🧫️cases/pocket-hole-jig.json", "pocket-hole-jig.json");
const boundary = inference + "🧪️tests/🔬️unit/🪛️pocket-jig/boundary/🦀️.rs";
const boundaryFixture = "pocket-hole-boundary-test.rs";
const focused = inference + "🧪️tests/🔬️machine-replay/🦀️.rs";
const mount = 'mod pocket_jig_boundary;';
if (await Bun.file(boundary).exists()) {
    assert.equal(await Bun.file(boundary).text(), await Bun.file(new URL("./" + boundaryFixture, import.meta.url)).text());
    assert((await read(focused)).includes(mount));
} else {
    await add(boundary, boundaryFixture);
    await edit(focused, source => source.trimEnd() + '\n#[path = "../🔬️unit/🪛️pocket-jig/boundary/🦀️.rs"]\n' + mount + '\n');
}
await edit(inference + "🛠️machine-planning/🦀️.rs", source => patch(source, "pub mod planer;",
    'pub mod planer;\n#[path = "🪛️pocket-jig/🦀️.rs"]\npub mod pocket_jig;'));
await edit(inference + "🌳tree/🦀️.rs", source => patch(source, "    JointerPass,", "    JointerPass,\n    PocketJigDrill,"));
await edit(inference + "🦀️.rs", source => {
    source = patch(source, "mod evaluation;", "mod evaluation;\npub use semio_s_artifact_process_process3d_machine_planning::pocket_jig;\npub use evaluation::pocket_jig_placement_at;");
    return patch(source, "fn selected_stock_rule_context(", `/// 📏 Applies the jig limits to the certified blank and its top-face perimeter.
pub fn pocket_jig_rule_context(plan: &pocket_jig::PocketJigPlan) -> ValidationContext {
    let [minimum, maximum] = plan.timber;
    let edge_distance = (0..2).map(|axis| (plan.entry[axis] - minimum[axis]).min(maximum[axis] - plan.entry[axis]))
        .fold(f64::INFINITY, f64::min);
    selected_stock_rule_context(plan.timber).with_placement(PlacementContext { edge_distance })
}

fn selected_stock_rule_context(`);
});
await edit(inference + "🌳tree/🧮️evaluation/🦀️.rs", before => {
    const firstUse = "use crate::circular::";
    let source = patch(before, firstUse, `use crate::pocket_jig::{plan_pocket_jig, PocketJig, PocketJigPlan};
#[path = "../🪛️pocket-jig-boundary/🦀️.rs"]
mod pocket_jig_boundary;

` + firstUse);
    const treeKind = "        ProcessMeasure::JointerPass { .. } => TreeMeasureKind::JointerPass,";
    source = patch(source, treeKind, treeKind + "\n        ProcessMeasure::PocketJigDrill { .. } => TreeMeasureKind::PocketJigDrill,");
    const record = "    let volume = kernel.volume(&handle)?;\n    let bounds = kernel.bounds_sync(&handle)?;";
    source = patch(source, record, `    let volume = kernel.volume(&handle)?;
    record_of_with_volume(kernel, handle, material, volume)
}

fn record_of_with_volume(kernel: &Brep, handle: GeometryHandle, material: Option<StockMaterial>, volume: f64) -> Result<PieceRecord, BrepError> {
    let bounds = kernel.bounds_sync(&handle)?;`);
    const anchor = "fn installed_circular_tool(";
    source = patch(source, anchor, `fn certified_pocket_jig(
    stock: Option<(StockMaterial, [[f64; 3]; 2])>,
    measure: &ProcessMeasure,
    occupied: impl IntoIterator<Item = [[f64; 3]; 2]>,
) -> Result<PocketJigPlan, &'static str> {
    let (StockMaterial::Timber, bounds) = stock.ok_or("pocket jig requires certified aligned timber")? else {
        return Err("pocket jig requires timber");
    };
    let ProcessMeasure::PocketJigDrill { ${settings.join(", ")}, entry } = measure else {
        return Err("expected an installed pocket jig");
    };
    let jig = PocketJig { ${settings.map(name => name + ": *" + name).join(", ")} };
    plan_pocket_jig(bounds, *entry, jig, occupied).map_err(|_| "the stopped bit, outlet, guide or pads fail the pocket jig setup")
}

` + anchor);
    const apply = "    if matches!(measure,ProcessMeasure::SlidingMiter { .. }) {";
    source = patch(source, apply, `    if matches!(measure, ProcessMeasure::PocketJigDrill { .. }) {
        let stock = input.certified_stock.map(|material| (material, [input.bounds.min, input.bounds.max]));
        let plan = certified_pocket_jig(stock, measure, std::iter::empty())
            .map_err(|reason| BrepError::InvalidInput(reason.into()))?;
        let (handle, volume) = pocket_jig_boundary::pocket_jig_remainder(kernel, &input.handle, &plan)?;
        let result = (|| {
            let remainder = record_of_with_volume(kernel, handle.clone(), input.material, volume)?;
            if !(0.0 < remainder.volume && remainder.volume < input.volume)
                || (0..3).any(|axis| (remainder.bounds.min[axis] - input.bounds.min[axis]).abs() > 1e-8
                    || (remainder.bounds.max[axis] - input.bounds.max[axis]).abs() > 1e-8)
            {
                return Err(BrepError::Operation("the pocket bore changed the timber exterior or left no valid cut".into()));
            }
            Ok(StepResult { outputs: vec![remainder], component: None, failure: None })
        })();
        if result.is_err() { kernel.dispose_sync(&handle); }
        return result;
    }
` + apply);
    const validate = "            let result = if let Err(reason) = validation {";
    source = patch(source, validate, `            let validation = validation.and_then(|()| {
                if !matches!(step.measure, ProcessMeasure::PocketJigDrill { .. }) { return Ok(()); }
                let stock = input_record.certified_stock.map(|material| (material, [input_record.bounds.min, input_record.bounds.max]));
                let occupied = assembly.slots.iter().filter(|slot| slot.consumer.is_none())
                    .map(|slot| [slot.record.bounds.min, slot.record.bounds.max]);
                certified_pocket_jig(stock, &step.measure, occupied).map(|_| ())
            });
` + validate);
    const next = "/// 🧭️ Fits the installed cutter and supports to a selected timber top face.\npub fn drum_planer_placement_at(";
    return patch(source, next, `/// 📍 Normalizes the selected top-face datum and certifies the pocket-jig placement.
pub fn pocket_jig_placement_at(
    scene: &ProcessWorkingScene, cursor: usize, input: &str,
    mut measure: ProcessMeasure, pointer: [f64; 3],
) -> Result<(ProcessMeasure, PocketJigPlan), BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let result = replay_tree(&mut preview.replay, scene, Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let piece = tree.leaves().find(|piece| piece.id == input)
                .ok_or_else(|| BrepError::InvalidInput("pocket jig input is not a live piece".into()))?;
            let [minimum, maximum] = piece.bounds;
            let top = maximum[2];
            let pick_tolerance = (8.0 * f32::EPSILON as f64 * top.abs().max(1.0))
                .min((top - minimum[2]) * 0.001);
            if !pointer.into_iter().all(f64::is_finite) || (pointer[2] - top).abs() > pick_tolerance {
                return Err(BrepError::InvalidInput("pick the top of the selected timber".into()));
            }
            let ProcessMeasure::PocketJigDrill { entry, .. } = &mut measure else {
                return Err(BrepError::InvalidInput("expected an installed pocket jig".into()));
            };
            *entry = [pointer[0], pointer[1], top];
            let occupied = tree.leaves().filter(|other| other.id != input)
                .map(|other| other.bounds);
            let plan = certified_pocket_jig(piece.certified_stock, &measure, occupied)
                .map_err(|reason| BrepError::InvalidInput(reason.into()))?;
            Ok((measure, plan))
        });
        preview.replay.retire_unreferenced();
        result
    })
}

` + next);
});
for (const [path, , after] of edits) {
    if (!path.endsWith(".rs")) continue;
    const formatted = Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt", "--edition", "2024", "--config", "skip_children=true", "--emit", "stdout"], {stdin: Buffer.from(after), stdout: "ignore", stderr: "pipe"});
    assert.equal(formatted.exitCode, 0, path + "\n" + formatted.stderr.toString());
}
assert(!Bun.argv.includes("--apply"));
export const plannedEdits = edits;
console.log("Staged selected-stock pocket jig planner and private boundary replay.");
