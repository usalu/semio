import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/", apply=Bun.argv.includes("--apply"), edits=[];
async function edit(part, changes){
  const name=root+part, before=await readFile(name,"utf8");
  let next=before;
  for(const [from,to] of changes){
    if(next.includes(to))continue;
    assert.equal(next.split(from).length,2,name+" "+from);
    next=next.replace(from,to);
  }
  edits.push([name,before,next]);
}
await edit("🌀️twist-drill-planning/🦀️.rs",[
  ["/// 🎯️ Checks the fitted full-diameter hole", `/// 🧱️ Keeps the drill's swept column clear of every neighboring member.
pub fn twist_drill_clear(plan: &TwistDrillPlan, occupied: impl IntoIterator<Item=[[f64;3];2]>) -> bool {
    let [x,y,z] = plan.entry;
    occupied.into_iter().all(|[min,max]| {
        if !min.into_iter().chain(max).all(f64::is_finite) || (0..3).any(|axis| min[axis]>=max[axis]) { return false; }
        if min[2]>=z || max[2]<=plan.tip_z { return true; }
        (x-x.clamp(min[0],max[0])).hypot(y-y.clamp(min[1],max[1]))>=plan.radius
    })
}

/// 🎯️ Checks the fitted full-diameter hole`],
]);
await edit("🌳tree/🧮️evaluation/🦀️.rs",[
  ["use crate::vibration::{advance_vibration,", "use crate::twist_drill::{DrillStop, TwistDrillPlan, TwistDrillTool, resolve_twist_drill, twist_drill_clear};\nuse crate::vibration::{advance_vibration,"],
  ["fn member_bounds(", `fn certified_twist_drill(
    stock: Option<(StockMaterial,[[f64;3];2])>, measure: &ProcessMeasure,
) -> Result<TwistDrillPlan, &'static str> {
    let ProcessMeasure::TwistDrill { radius, point_angle, fluted_depth, stroke, bore_depth, remaining_web, clearance, through, required_material, pose } = measure else {
        return Err("expected a twist drill");
    };
    let (material,bounds) = stock.ok_or("twist drilling requires an aligned rectangular blank with declared material")?;
    let tool = TwistDrillTool { radius:*radius, point_angle:*point_angle, fluted_depth:*fluted_depth, stroke:*stroke, required_material:*required_material };
    let stop = if *through { DrillStop::Through { clearance:*clearance } }
        else { DrillStop::Blind { bore_depth:*bore_depth, remaining_web:*remaining_web } };
    resolve_twist_drill(bounds,Some(material),tool,stop,pose)
        .ok_or("drill entry, material, flute, stroke or remaining web is outside the installed limits")
}

fn member_bounds(`],
  ["fn run_step(kernel: &mut Brep, input: &PieceRecord, stock_pose:", "fn run_step(kernel: &mut Brep, input: &PieceRecord, stock_pose:"],
  ["    if matches!(measure, ProcessMeasure::SpotWeld { .. }) {", `    if matches!(measure, ProcessMeasure::TwistDrill { .. }) {
        let bounds = input.certified_stock.map(|material| (material,[input.bounds.min,input.bounds.max]));
        let plan = certified_twist_drill(bounds, measure).map_err(|reason| BrepError::InvalidInput(reason.into()))?;
        let handle = kernel.top_entry_bore_sync(&input.handle,plan.entry,plan.radius,plan.shoulder_z,plan.tip_z)?;
        let mut output = record_of(kernel,handle,input.material)?;
        if plan.through {
            output.bore = kernel.topological_open_bore(output.handle.as_str());
            if output.bore.is_none() {
                kernel.dispose_sync(&output.handle);
                return Err(BrepError::Operation("through twist drilling did not produce a certified open bore".into()));
            }
        }
        output.volume = input.volume - plan.removed_volume;
        return Ok(StepResult { outputs:vec![output], component:None, failure:None });
    }
    if matches!(measure, ProcessMeasure::SpotWeld { .. }) {`],
  ["        ProcessMeasure::BlindRivet { .. } => TreeMeasureKind::BlindRivet,", "        ProcessMeasure::BlindRivet { .. } => TreeMeasureKind::BlindRivet,\n        ProcessMeasure::TwistDrill { .. } => TreeMeasureKind::TwistDrill,"],
  ["            let result = if let Err(reason) = validation {", `            let validation = validation.and_then(|()| {
                if !matches!(step.measure,ProcessMeasure::TwistDrill { .. }) { return Ok(()); }
                let stock = input_record.certified_stock.map(|material| (material,[input_record.bounds.min,input_record.bounds.max]));
                let plan = certified_twist_drill(stock,&step.measure)?;
                let occupied = assembly.slots.iter().filter(|slot| slot.consumer.is_none())
                    .map(|slot| [slot.record.bounds.min,slot.record.bounds.max]);
                twist_drill_clear(&plan,occupied).then_some(()).ok_or("a neighboring member blocks the drill travel")
            });
            let result = if let Err(reason) = validation {`],
  ["/// 🧱️ Proves an independent blank", `/// 🌀️ Resolves the selected workpiece and verifies free travel with the same replay certificate.
pub fn twist_drill_plan_at(scene: &ProcessWorkingScene, cursor: usize, input: &str, measure: &ProcessMeasure) -> Result<TwistDrillPlan,BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let result = replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let piece = tree.leaves().find(|piece| piece.id==input)
                .ok_or_else(|| BrepError::InvalidInput("twist drill input is not a live piece".into()))?;
            let plan = certified_twist_drill(piece.certified_stock,measure).map_err(|reason| BrepError::InvalidInput(reason.into()))?;
            twist_drill_clear(&plan,tree.leaves().filter(|piece| piece.id!=input).map(|piece| piece.bounds))
                .then_some(plan).ok_or_else(|| BrepError::Operation("a neighboring member blocks the drill travel".into()))
        });
        preview.replay.retire_unreferenced();
        result
    })
}

/// 🧱️ Proves an independent blank`],
]);
await edit("🌳tree/🦀️.rs",[["    BlindRivet,", "    BlindRivet,\n    TwistDrill,"]]);
await edit("🦀️.rs",[
  ["pub use evaluation::{blind_rivet_plan_at,", "pub use evaluation::{twist_drill_plan_at, blind_rivet_plan_at,"],
  ["ProcessMeasure::BlindRivet { .. } | ProcessMeasure::SpotWeld { .. } | ProcessMeasure::PlaceMember { .. } | ProcessMeasure::BandSawCurve", "ProcessMeasure::TwistDrill { .. } | ProcessMeasure::BlindRivet { .. } | ProcessMeasure::SpotWeld { .. } | ProcessMeasure::PlaceMember { .. } | ProcessMeasure::BandSawCurve"],
  ["        ProcessMeasure::Drill { radius, depth, .. } => std::f64::consts::PI * radius * radius * depth,", `        ProcessMeasure::Drill { radius, depth, .. } => std::f64::consts::PI * radius * radius * depth,
        ProcessMeasure::TwistDrill { radius, bore_depth, stroke, through, .. } => {
            std::f64::consts::PI * radius * radius * if *through { *stroke } else { *bore_depth }
        },`],
]);
if(apply){
  for(const [file,before] of edits)assert.equal(await readFile(file,"utf8"),before,file);
  for(const [file,before,next] of edits){
    assert.equal(await readFile(file,"utf8"),before,file);
    if(before!==next)await writeFile(file,next);
  }
}
console.log((apply?"Applied":"Verified prospective")+" twist drill replay, clearance and open bore certificate");
