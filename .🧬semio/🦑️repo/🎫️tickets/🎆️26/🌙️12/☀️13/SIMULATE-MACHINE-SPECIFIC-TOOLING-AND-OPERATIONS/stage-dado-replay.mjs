import assert from "node:assert/strict";
import { readFile,writeFile } from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/";
const changes=[];
async function edit(part, edits) {
 const file=root+part; const before=await readFile(file,"utf8");let after=before;
 for(const [a,z] of edits){assert.equal(after.split(a).length,2,file+" "+a);after=after.replace(a,z);}
 changes.push([file,before,after]);
}
await edit("🦀️.rs",[
["pub use evaluation::{move_member_bounds_at,", "pub use evaluation::{dado_placement_at, move_member_bounds_at,"],
["pub use semio_s_artifact_process_process3d_machine_planning::move_member;","pub use semio_s_artifact_process_process3d_machine_planning::move_member;\npub use semio_s_artifact_process_process3d_machine_planning::dado;"],
["        ProcessMeasure::MoveMember { .. } | ProcessMeasure::DadoCut { .. } | ProcessMeasure::BlindRivet",
 "        ProcessMeasure::DadoCut { width, exposure, feed: [start,end], .. } => width * exposure * (end-start).max(0.0),\n        ProcessMeasure::MoveMember { .. } | ProcessMeasure::BlindRivet"],
]);
await edit("🌳tree/🦀️.rs", [["    MoveMember,","    MoveMember,\n    DadoCut,"]]);
await edit("🌳tree/🧮️evaluation/🦀️.rs",[
["use crate::move_member::translated_member_bounds;", "use crate::move_member::translated_member_bounds;\nuse crate::dado::{DadoPass, DadoPlan, DadoTool, dado_shape, dado_travel_is_clear, plan_dado};"],
["fn movable_member(material:",`fn certified_dado(stock: Option<(StockMaterial, [[f64; 3]; 2])>, measure: &ProcessMeasure) -> Result<(DadoPlan, f64), &'static str> {
    let ProcessMeasure::DadoCut { radius, width, exposure, remaining_web, travel, feed, fence } = measure else {
        return Err("expected a stacked dado cutter");
    };
    let (material, bounds) = stock.ok_or("dado requires a certified aligned timber blank")?;
    let tool = DadoTool { radius:*radius, width:*width, exposure:*exposure, remaining_web:*remaining_web, travel:*travel };
    let pass = DadoPass { feed:*feed, fence:*fence };
    plan_dado(bounds, material==StockMaterial::Timber, tool, pass, Brep::annular_drill_tolerance())
        .map(|plan| (plan,*radius)).ok_or("dado cutter, feed, fence or remaining web exceeds the installed limits")
}

fn movable_member(material:`],
["    if let ProcessMeasure::MoveMember { offset } = measure {",`    if matches!(measure,ProcessMeasure::DadoCut { .. }) {
        let bounds = [input.bounds.min,input.bounds.max];
        let (plan, _) = certified_dado(input.certified_stock.map(|material| (material,bounds)),measure)
            .map_err(|reason| BrepError::InvalidInput(reason.into()))?;
        let handle = dado_shape(kernel,bounds,plan)?;
        let mut output = record_of(kernel,handle,input.material)?;
        output.volume = input.volume - plan.removed_volume;
        return Ok(StepResult { outputs:vec![output], component:None, failure:None });
    }
    if let ProcessMeasure::MoveMember { offset } = measure {`],
["        ProcessMeasure::MoveMember { .. } => TreeMeasureKind::MoveMember,",
 "        ProcessMeasure::MoveMember { .. } => TreeMeasureKind::MoveMember,\n        ProcessMeasure::DadoCut { .. } => TreeMeasureKind::DadoCut,"],
["            let result = if let Err(reason) = validation {",`            let validation = validation.and_then(|()| {
                if !matches!(step.measure,ProcessMeasure::DadoCut { .. }) { return Ok(()); }
                let stock = input_record.certified_stock.map(|material| (material,[input_record.bounds.min,input_record.bounds.max]));
                let (plan,radius) = certified_dado(stock,&step.measure)?;
                let occupied = assembly.slots.iter().filter(|slot| slot.consumer.is_none())
                    .map(|slot| [slot.record.bounds.min,slot.record.bounds.max]);
                dado_travel_is_clear(plan,radius,occupied).then_some(()).ok_or("a neighboring member blocks the cutter sweep")
            });
            let result = if let Err(reason) = validation {`],
["/// 🛷️ Resolves a live selected member",`/// 🪚️ Fits a complete table feed to the selected timber and the pointer's fence line.
pub fn dado_placement_at(
    scene: &ProcessWorkingScene, cursor: usize, input: &str, mut measure: ProcessMeasure, pointer: [f64;3],
) -> Result<(ProcessMeasure,DadoPlan), BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let result = replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let piece = tree.leaves().find(|piece| piece.id==input)
                .ok_or_else(|| BrepError::InvalidInput("dado input is not a live piece".into()))?;
            let ProcessMeasure::DadoCut { radius, exposure, feed, fence, .. } = &mut measure else {
                return Err(BrepError::InvalidInput("expected a stacked dado cutter".into()));
            };
            let [min,max] = piece.bounds;
            let tolerance = Brep::annular_drill_tolerance();
            if !pointer.into_iter().all(f64::is_finite) || (pointer[2]-max[2]).abs()>tolerance
                || pointer[0]<min[0] || pointer[0]>max[0] {
                return Err(BrepError::InvalidInput("choose a fence line on the top face".into()));
            }
            let approach = (*exposure * (2.0 * *radius - *exposure)).sqrt() + 2.0*tolerance;
            *feed = [min[0]-approach,max[0]+approach];
            *fence = pointer[1];
            let (plan,radius) = certified_dado(piece.certified_stock,&measure).map_err(|reason| BrepError::InvalidInput(reason.into()))?;
            let occupied = tree.leaves().filter(|other| other.id!=input).map(|other| other.bounds);
            if !dado_travel_is_clear(plan,radius,occupied) { return Err(BrepError::Operation("a neighboring member blocks the cutter sweep".into())); }
            Ok((measure,plan))
        });
        preview.replay.retire_unreferenced();
        result
    })
}

/// 🛷️ Resolves a live selected member`],
]);
if(Bun.argv.includes("--apply"))for(const [file,before,after] of changes){assert.equal(await readFile(file,"utf8"),before,file);await writeFile(file,after);}
console.log((Bun.argv.includes("--apply")?"Mounted":"Verified prospective")+" table saw dado replay and admission");
