import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/";
export const plannedEdits=[];
async function edit(part, edits) {
    const file=root+part, before=await readFile(file,"utf8");
    let after=before;
    for (const [anchor,replacement] of edits) {
        assert.equal(after.split(anchor).length,2,file+" "+anchor);
        after=after.replace(anchor,()=>replacement);
    }
    plannedEdits.push([file,before,after]);
}
const planner=root+"🛠️machine-planning/🪚️horizontal-band/🦀️.rs";
assert(!(await Bun.file(planner).exists()));
const pure=await readFile(import.meta.dir+"/metal-bandsaw-planner.rs","utf8");
const fixture=root+"🧪️tests/🧫️cases/horizontal-band.json";
assert(!(await Bun.file(fixture).exists()));
plannedEdits.push(
    [planner,null,pure],
    [fixture,null,await readFile(import.meta.dir+"/metal-bandsaw-crosscut.json","utf8")],
);
await edit("🛠️machine-planning/🦀️.rs", [
    ['pub mod plunge_groove;', 'pub mod plunge_groove;\n#[path = "🪚️horizontal-band/🦀️.rs"]\npub mod horizontal_band;'],
]);
await edit("🦀️.rs", [
    ["::{dado,plunge_groove};", "::{dado,horizontal_band,plunge_groove};"],
    ["fn selected_stock_rule_context(", `
/// 🧱️ Applies the installed square-cut rules to the original certified metal bar.
pub fn horizontal_band_rule_context(plan: &horizontal_band::MetalBandsawPlan) -> ValidationContext {
    let [minimum,maximum]=[plan.pieces[0][0],plan.pieces[1][1]];
    selected_stock_rule_context([minimum,maximum])
}

fn selected_stock_rule_context(`],
    ["pub use evaluation::{plunge_placement_at,", "pub use evaluation::{horizontal_band_placement_at,plunge_placement_at,"],
]);
await edit("🌳tree/🦀️.rs", [["    PlungeGroove,","    PlungeGroove,\n    HorizontalBandCrosscut,"]]);
const certification = `fn certified_horizontal_band(
    stock: Option<(StockMaterial, [[f64; 3]; 2])>,
    measure: &ProcessMeasure,
    occupied: impl IntoIterator<Item = [[f64; 3]; 2]>,
) -> Result<MetalBandsawPlan, &'static str> {
    let ProcessMeasure::HorizontalBandCrosscut {
        kerf, blade_width, throat_depth, max_cut_height, minimum_clamp_length,
        minimum_offcut_length, approach_clearance, station,
    } = measure else {
        return Err("expected a horizontal band saw crosscut");
    };
    let (material, bounds) = stock.ok_or("horizontal band saw needs an aligned certified solid bar")?;
    let [min,max] = bounds;
    let y = min[1] + (max[1] - min[1]) * 0.5;
    let cut = MetalBandsawCut {
        station: *station,
        approach: [*station, y, max[2] + *approach_clearance],
        contact: [*station, y, max[2]],
        finish: [*station, y, min[2]],
    };
    let settings = MetalBandsawSettings {
        kerf: *kerf, blade_width: *blade_width, throat_depth: *throat_depth,
        max_cut_height: *max_cut_height, minimum_clamp_length: *minimum_clamp_length,
        minimum_offcut_length: *minimum_offcut_length, approach_clearance: *approach_clearance,
    };
    let occupied: Vec<_> = occupied.into_iter().collect();
    plan_metal_bandsaw(bounds, material == StockMaterial::MildSteel, settings, cut, &occupied, Brep::annular_drill_tolerance())
        .ok_or("the bar or offcut exceeds the blade, clamp, or clearance limits")
}

`;
const placement = `/// 📏️ Fits the installed horizontal band at a square station on the live selected bar.
pub fn horizontal_band_placement_at(
    scene: &ProcessWorkingScene, cursor: usize, input: &str,
    mut measure: ProcessMeasure, pointer: [f64; 3],
) -> Result<(ProcessMeasure, MetalBandsawPlan), BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let result = replay_tree(&mut preview.replay, scene, Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let piece = tree.leaves().find(|piece| piece.id == input)
                .ok_or_else(|| BrepError::InvalidInput("band saw input is not a live piece".into()))?;
            let ProcessMeasure::HorizontalBandCrosscut { station, .. } = &mut measure else {
                return Err(BrepError::InvalidInput("expected a horizontal band saw crosscut".into()));
            };
            let [minimum, maximum] = piece.bounds;
            let z = maximum[2];
            let pick_tolerance = (8.0 * f32::EPSILON as f64 * z.abs().max(1.0))
                .min((z - minimum[2]) * 0.001);
            if !pointer.into_iter().all(f64::is_finite) || (pointer[2] - z).abs() > pick_tolerance
                || pointer[1] < minimum[1] || pointer[1] > maximum[1] {
                return Err(BrepError::InvalidInput("pick the crosscut station on the selected top face".into()));
            }
            *station = pointer[0];
            let occupied = tree.leaves().filter(|other| other.id != input).map(|other| other.bounds);
            let plan = certified_horizontal_band(piece.certified_stock, &measure, occupied)
                .map_err(|reason| BrepError::InvalidInput(reason.into()))?;
            Ok((measure, plan))
        });
        preview.replay.retire_unreferenced();
        result
    })
}

`;
const boxRun=`fn certified_box_outputs(
    kernel: &mut Brep, input: &PieceRecord, pieces: impl IntoIterator<Item = [[f64;3];2]>,
) -> Result<StepResult, BrepError> {
    let mut outputs = Vec::new();
    let result = (|| {
        for [min,max] in pieces {
            let pose = Pose { position: std::array::from_fn(|axis| min[axis] + (max[axis] - min[axis]) * 0.5), ..Pose::default() };
            let solid = WorkingSolid::Box { width: max[0] - min[0], depth: max[1] - min[1], height: max[2] - min[2] };
            let handle = solid_for_spec(kernel, &solid, &pose)?;
            match record_of(kernel, handle.clone(), input.material) {
                Ok(mut record) => {
                    record.certified_stock = input.certified_stock;
                    outputs.push(record);
                }
                Err(error) => {
                    kernel.dispose_sync(&handle);
                    return Err(error);
                }
            }
        }
        Ok(())
    })();
    if let Err(error) = result {
        for record in outputs { kernel.dispose_sync(&record.handle); }
        return Err(error);
    }
    Ok(StepResult { outputs, component: None, failure: None })
}

`;
await edit("🌳tree/🧮️evaluation/🦀️.rs", [
    ["use crate::plunge_groove::", "use crate::horizontal_band::{MetalBandsawCut, MetalBandsawPlan, MetalBandsawSettings, plan_metal_bandsaw};\nuse crate::plunge_groove::"],
    ["fn certified_plunge(", certification+"fn certified_plunge("],
    ["fn run_step(kernel:", boxRun+"fn run_step(kernel:"],
    ["    if matches!(measure,ProcessMeasure::PlungeGroove { .. }) {",`    if matches!(measure, ProcessMeasure::HorizontalBandCrosscut { .. }) {
        let stock = input.certified_stock.map(|material| (material, [input.bounds.min,input.bounds.max]));
        let plan = certified_horizontal_band(stock, measure, std::iter::empty())
            .map_err(|reason| BrepError::InvalidInput(reason.into()))?;
        return certified_box_outputs(kernel, input, plan.pieces);
    }
    if matches!(measure,ProcessMeasure::PlungeGroove { .. }) {`],
    [`        let mut outputs = Vec::with_capacity(plan.pieces.len());
        for [min, max] in plan.pieces {
            let pose = Pose { position: std::array::from_fn(|axis| min[axis] + (max[axis] - min[axis]) * 0.5), ..Pose::default() };
            let shape = WorkingSolid::Box { width: max[0] - min[0], depth: max[1] - min[1], height: max[2] - min[2] };
            let handle = solid_for_spec(kernel, &shape, &pose)?;
            let mut record = record_of(kernel, handle, input.material)?;
            record.certified_stock = input.certified_stock;
            outputs.push(record);
        }
        return Ok(StepResult { outputs, component: None, failure: None });`,
    "        return certified_box_outputs(kernel, input, plan.pieces);"],
    ["        ProcessMeasure::PlungeGroove { .. } => TreeMeasureKind::PlungeGroove,","        ProcessMeasure::PlungeGroove { .. } => TreeMeasureKind::PlungeGroove,\n        ProcessMeasure::HorizontalBandCrosscut { .. } => TreeMeasureKind::HorizontalBandCrosscut,"],
    ["            let result = if let Err(reason) = validation {",`            let validation = validation.and_then(|()| {
                if !matches!(step.measure, ProcessMeasure::HorizontalBandCrosscut { .. }) { return Ok(()); }
                let stock = input_record.certified_stock.map(|material| (material, [input_record.bounds.min,input_record.bounds.max]));
                let occupied = assembly.slots.iter().filter(|slot| slot.consumer.is_none())
                    .map(|slot| [slot.record.bounds.min,slot.record.bounds.max]);
                certified_horizontal_band(stock,&step.measure,occupied).map(|_| ())
            });
            let result = if let Err(reason) = validation {`],
    ["/// 🛤️ Fits the two stopped-groove endpoints", placement+"/// 🛤️ Fits the two stopped-groove endpoints"],
]);
await edit("🧪️tests/🔬️unit/🦀️.rs", [
    ["mod plunge_groove_replay;", "mod plunge_groove_replay;\n#[path = \"🪚️horizontal-band/replay/🦀️.rs\"]\nmod horizontal_band_replay;"],
]);
const replayTest=root+"🧪️tests/🔬️unit/🪚️horizontal-band/replay/🦀️.rs";
assert(!(await Bun.file(replayTest).exists()));
plannedEdits.push([replayTest,null,await readFile(import.meta.dir+"/horizontal-band-replay-test.rs","utf8")]);
for (const [file,,after] of plannedEdits) {
    if (!file.endsWith(".rs")) continue;
    const syntax=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});
    assert.equal(syntax.exitCode,0,file+" "+syntax.stderr.toString());
}
console.log("Verified staged horizontal metal band certification, exact two-box replay and placement");
