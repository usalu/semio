import assert from "node:assert/strict";
import { readFile,writeFile,mkdir } from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/";
const changes=[];
async function edit(part, edits) {
 const file=root+part; const before=await readFile(file,"utf8");let after=before;
 for(const [a,z] of edits){assert.equal(after.split(a).length,2,file+" "+a);after=after.replace(a,z);}
 changes.push([file,before,after]);
}
await edit("🦀️.rs",[
["pub use semio_s_artifact_process_process3d_machine_planning::dado;",
 "pub use semio_s_artifact_process_process3d_machine_planning::{dado,plunge_groove};"],
["pub use evaluation::{dado_placement_at,","pub use evaluation::{plunge_placement_at,dado_placement_at,"],
["pub fn dado_rule_context(plan: &dado::DadoPlan) -> ValidationContext {\n    let [min,max] = plan.stock_bounds();","pub fn dado_rule_context(plan: &dado::DadoPlan) -> ValidationContext {\n    selected_stock_rule_context(plan.stock_bounds())\n}\n\n/// 📐️ Evaluates installed saw rules against the certified selected timber.\npub fn plunge_rule_context(plan: &plunge_groove::PlungePlan) -> ValidationContext {\n    selected_stock_rule_context(plan.stock_bounds())\n}\n\nfn selected_stock_rule_context([min,max]:[[f64;3];2]) -> ValidationContext {"],
]);
await edit("🌳tree/🦀️.rs", [["    DadoCut,","    DadoCut,\n    PlungeGroove,"]]);
await edit("🌳tree/🧮️evaluation/🦀️.rs",[
["use crate::dado::{DadoPass, DadoPlan, DadoTool, dado_shape, dado_travel_is_clear, plan_dado};",
 "use crate::dado::{DadoPass, DadoPlan, DadoTool, dado_shape, dado_travel_is_clear, plan_dado};\nuse crate::plunge_groove::{PlungePlan,PlungeTool,plan_plunge_groove,plunge_shape,plunge_travel_is_clear};"],
["fn certified_dado(stock:",`fn certified_plunge(
    stock: Option<(StockMaterial,[[f64;3];2])>, measure: &ProcessMeasure,
) -> Result<(PlungeTool,PlungePlan), &'static str> {
    let ProcessMeasure::PlungeGroove { radius,kerf,depth,min_web,travel,start,end }=measure else {
        return Err("expected a circular stopped groove");
    };
    let (material,bounds)=stock.ok_or("stopped groove requires a certified aligned timber blank")?;
    let tool=PlungeTool {radius:*radius,kerf:*kerf,depth:*depth,min_web:*min_web,travel:*travel};
    let plan=plan_plunge_groove(bounds,material==StockMaterial::Timber,tool,[*start,*end],Brep::annular_drill_tolerance())
        .ok_or("both circular ends and remaining web must fit within the installed saw travel")?;
    Ok((tool,plan))
}

fn certified_dado(stock:`],
["    if matches!(measure,ProcessMeasure::DadoCut { .. }) {",`    if matches!(measure,ProcessMeasure::PlungeGroove { .. }) {
        let bounds=[input.bounds.min,input.bounds.max];
        let (tool,plan)=certified_plunge(input.certified_stock.map(|material|(material,bounds)),measure)
            .map_err(|reason|BrepError::InvalidInput(reason.into()))?;
        let handle=plunge_shape(kernel,&input.handle,&plan,tool)?;
        let mut output=record_of(kernel,handle,input.material)?;
        output.volume=input.volume-plan.removed_volume;
        return Ok(StepResult{outputs:vec![output],component:None,failure:None});
    }
    if matches!(measure,ProcessMeasure::DadoCut { .. }) {`],
["        ProcessMeasure::DadoCut { .. } => TreeMeasureKind::DadoCut,",
 "        ProcessMeasure::DadoCut { .. } => TreeMeasureKind::DadoCut,\n        ProcessMeasure::PlungeGroove { .. } => TreeMeasureKind::PlungeGroove,"],
["            let result = if let Err(reason) = validation {",`            let validation=validation.and_then(|()| {
                if !matches!(step.measure,ProcessMeasure::PlungeGroove { .. }) {return Ok(());}
                let stock=input_record.certified_stock.map(|material|(material,[input_record.bounds.min,input_record.bounds.max]));
                let (tool,plan)=certified_plunge(stock,&step.measure)?;
                let occupied=assembly.slots.iter().filter(|slot|slot.consumer.is_none())
                    .map(|slot|[slot.record.bounds.min,slot.record.bounds.max]);
                plunge_travel_is_clear(&plan,tool,occupied).then_some(()).ok_or("a neighboring member blocks the blade sweep")
            });
            let result = if let Err(reason) = validation {`],
["/// 🪚️ Fits a complete table feed",`/// 🛤️ Fits the two stopped-groove endpoints on the selected live timber member.
pub fn plunge_placement_at(
    scene:&ProcessWorkingScene,cursor:usize,input:&str,mut measure:ProcessMeasure,picks:[[f64;3];2],
) -> Result<(ProcessMeasure,PlungeTool,PlungePlan),BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let piece=tree.leaves().find(|piece|piece.id==input)
                .ok_or_else(||BrepError::InvalidInput("stopped groove input is not a live piece".into()))?;
            let ProcessMeasure::PlungeGroove {start,end,..}=&mut measure else {
                return Err(BrepError::InvalidInput("expected a stopped circular groove".into()));
            };
            let (_, [minimum,maximum])=piece.certified_stock
                .ok_or_else(||BrepError::InvalidInput("stopped groove requires certified timber stock".into()))?;
            let top=maximum[2];
            let pick_tolerance=(8.0*f32::EPSILON as f64*top.abs().max(1.0))
                .min((top-minimum[2])*0.001);
            if picks.iter().any(|pick| !pick.iter().all(|coordinate|coordinate.is_finite())
                ||(pick[2]-top).abs()>pick_tolerance) {
                return Err(BrepError::InvalidInput("pick two points on the selected top face".into()));
            }
            [*start,*end]=picks.map(|[x,y,_]|[x,y,top]);
            let (tool,plan)=certified_plunge(piece.certified_stock,&measure).map_err(|reason|BrepError::InvalidInput(reason.into()))?;
            let occupied=tree.leaves().filter(|other|other.id!=input).map(|other|other.bounds);
            if !plunge_travel_is_clear(&plan,tool,occupied) {
                return Err(BrepError::Operation("a neighboring member blocks the blade sweep".into()));
            }
            Ok((measure,tool,plan))
        });
        preview.replay.retire_unreferenced();
        result
    })
}

/// 🪚️ Fits a complete table feed`],
]);
await edit("🧪️tests/🔬️unit/🦀️.rs", [
    ["mod dado_replay;", "mod dado_replay;\n#[path = \"🪚️plunge-groove/replay/🦀️.rs\"]\nmod plunge_groove_replay;"],
]);
const testDirectory=root+"🧪️tests/🔬️unit/🪚️plunge-groove/replay";
const testFile=testDirectory+"/🦀️.rs";
assert(!(await Bun.file(testFile).exists()),testFile);
assert(testFile.length<=256,testFile);
if(Bun.argv.includes("--apply")){
    for(const [file,before] of changes)assert.equal(await readFile(file,"utf8"),before,file);
    await mkdir(testDirectory,{recursive:true});
    await writeFile(testFile,await readFile(import.meta.dir+"/plunge-groove-replay-test.rs","utf8"));
    for(const [file,before,after] of changes){
        assert.equal(await readFile(file,"utf8"),before,file);
        await writeFile(file,after);
    }
}
console.log((Bun.argv.includes("--apply")?"Mounted":"Verified prospective")+" finite circular groove replay and supported stock admission");

export const plannedEdits=[...changes,[testFile,null,await readFile(import.meta.dir+"/plunge-groove-replay-test.rs","utf8")]];
