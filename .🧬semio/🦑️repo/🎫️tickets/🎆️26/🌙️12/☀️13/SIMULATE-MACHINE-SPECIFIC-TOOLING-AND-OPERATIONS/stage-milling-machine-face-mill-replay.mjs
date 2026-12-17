import assert from "node:assert/strict";
import {resolve} from "node:path";

const artifact="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d";
const inf=artifact+"/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences";
const cut=artifact+"/🔨️modules/🪚️cut-planning",mp=inf+"/🛠️machine-planning";
const prefix=globalThis.millingFaceReplayPrefix,edits=[];
const once=(text,anchor,replacement)=>{
    assert(anchor&&text.split(anchor).length===2,anchor);
    return text.replace(anchor,()=>replacement);
};
async function edit(path,rewrite){
    const before=prefix?.get(path)??await Bun.file(path).text();
    edits.push([path,before,rewrite(before)]);
}
async function add(path,value){
    assert(!prefix?.has(path)&&!await Bun.file(path).exists(),path);
    edits.push([path,null,value]);
}

await add(cut+"/🛠️face-mill/🦀️.rs",await Bun.file(import.meta.dir+"/milling-machine-face-mill.rs").text());
await edit(cut+"/🦀️.rs",s=>once(s,"pub mod hollow_chisel_mortiser;","pub mod hollow_chisel_mortiser;\n#[path = \"🛠️face-mill/🦀️.rs\"]\npub mod milling_face;"));
await edit(mp+"/🦀️.rs",s=>once(s,"pub use process3d_cut_plans::hollow_chisel_mortiser;","pub use process3d_cut_plans::{hollow_chisel_mortiser,milling_face};"));
await edit(mp+"/🪚️recipe-adapters/🦀️.rs",s=>s.trimEnd()+`

/// 🛠️ Proves an insert face-mill sequence on a clamped steel surface before replacing the certified solid.
pub fn certified_milling_face(
    stock:Option<(StockMaterial,[[f64;3];2])>,measure:&ProcessMeasure,
    occupied:impl IntoIterator<Item=[[f64;3];2]>,
)->Result<crate::milling_face::Plan,&'static str>{
    use crate::milling_face::{Material,Settings,Witness,plan};
    let Some((StockMaterial::MildSteel,bounds))=stock else{return Err("face mill needs certified mild steel")};
    let ProcessMeasure::MillingMachineFaceMill{
        cutter_diameter,cut_depth,table_width,table_depth,maximum_pass_depth,minimum_overlap,cutter_height,
        arbor_radius,arbor_height,entry_clearance,retract_height,feed_speed,retract_speed,spindle_hz,inserts,
        datum,table_min,table_max,support_min,support_max,jaw_low_min,jaw_low_max,jaw_high_min,jaw_high_max,
        travel_min,travel_max,jaws_locked,coolant_flow,chip_guard,
    }=measure else{return Err("expected milling machine face mill")};
    let settings=Settings{
        cutter_diameter:*cutter_diameter,cut_depth:*cut_depth,table_width:*table_width,table_depth:*table_depth,
        maximum_pass_depth:*maximum_pass_depth,minimum_overlap:*minimum_overlap,cutter_height:*cutter_height,
        arbor_radius:*arbor_radius,arbor_height:*arbor_height,entry_clearance:*entry_clearance,retract_height:*retract_height,
        feed_speed:*feed_speed,retract_speed:*retract_speed,spindle_hz:*spindle_hz,inserts:*inserts,
    };
    let witness=Witness{
        table:[*table_min,*table_max],support:[*support_min,*support_max],
        jaws:[[*jaw_low_min,*jaw_low_max],[*jaw_high_min,*jaw_high_max]],
        spindle_travel:[*travel_min,*travel_max],jaws_locked:*jaws_locked,coolant_flow:*coolant_flow,chip_guard:*chip_guard,
    };
    plan(bounds,Material::MildSteel,*datum,settings,witness,&occupied.into_iter().collect::<Vec<_>>())
}
`);

const exportPlan=s=>{
    const row=s.split("\n").find(l=>l.startsWith("pub use semio_s_artifact_process_process3d_machine_planning::{"));
    return once(s,row,once(row,"finishing_spray,","finishing_spray,milling_face,"));
};
await edit(artifact+"/🔨️modules/🌳️replay-core/🦀️.rs",exportPlan);
await edit(inf+"/🦀️.rs",s=>{
    s=exportPlan(s);
    s=once(s,"pub use evaluation::{","pub use evaluation::milling_face_placement_at;\npub use evaluation::{");
    const anchor="//#endregion 🔖️CapabilityValidation";
    return once(s,anchor,`/// 📏️ Reports the complete face dimensions the installed milling table must support.
pub fn milling_face_rule_context(plan:&milling_face::Plan)->ValidationContext{
    let [lo,hi]=plan.retained;
    ValidationContext{
        stock_width:hi[0]-lo[0],stock_depth:hi[1]-lo[1],
        stock_height:plan.removed[1][2]-lo[2],placement:None,
    }
}
`+anchor);
});
await edit(inf+"/🌳tree/🦀️.rs",s=>once(s,"    FinishingBoothSprayFan,","    FinishingBoothSprayFan,\n    MillingMachineFaceMill,"));
const use="use semio_s_artifact_process_process3d_machine_planning::recipe_adapters::certified_milling_face;";
await edit(inf+"/🌳tree/🧮️evaluation/🦀️.rs",s=>{
    const imported=s.split("\n").find(x=>x.startsWith("use semio_s_artifact_process_process3d_machine_planning::recipe_adapters::"));
    s=once(s,imported,use+"\n"+imported);
    const cut="    if matches!(measure,ProcessMeasure::FinishingBoothSprayFan { .. }) {";
    s=once(s,cut,`    if matches!(measure,ProcessMeasure::MillingMachineFaceMill{..}) {
        if !origin.is_some_and(|o|o.machine_id=="millingMachine"&&o.capability_id=="faceMill"){
            return Err(BrepError::InvalidInput("face mill requires its milling machine capability".into()));
        }
        let stock=input.certified_stock.map(|m|(m,[input.bounds.min,input.bounds.max]));
        let plan=certified_milling_face(stock,measure,std::iter::empty()).map_err(|why|BrepError::InvalidInput(why.into()))?;
        let expected=plan.volume_retained+plan.volume_removed;
        let tolerance=1e-12_f64.max(expected*1e-8);
        if (input.volume-expected).abs()>tolerance{
            return Err(BrepError::Operation("face mill input volume differs from certified steel".into()));
        }
        let result=certified_box_outputs(kernel,input,[plan.retained])?;
        let output=&result.outputs[0];
        let closed=kernel.validate_gate_sync(&output.handle).is_ok();
        if !closed||(output.volume-plan.volume_retained).abs()>tolerance||(input.volume-output.volume-plan.volume_removed).abs()>tolerance{
            kernel.dispose_sync(&output.handle);
            return Err(BrepError::Operation("face mill failed to preserve the admitted retained block".into()));
        }
        return Ok(result);
    }
`+cut);
    const kind="        ProcessMeasure::FinishingBoothSprayFan { .. } => TreeMeasureKind::FinishingBoothSprayFan,";
    s=once(s,kind,kind+"\n        ProcessMeasure::MillingMachineFaceMill { .. } => TreeMeasureKind::MillingMachineFaceMill,");
    const result="            let result = if let Err(reason) = validation {";
    s=once(s,result,`            let validation=validation.and_then(|()|{
                if !matches!(step.measure,ProcessMeasure::MillingMachineFaceMill{..}){return Ok(());}
                let stock=input_record.certified_stock.map(|m|(m,[input_record.bounds.min,input_record.bounds.max]));
                let occupied=assembly.slots.iter().enumerate().filter(|(index,slot)|*index!=input&&slot.consumer.is_none())
                    .map(|(_,slot)|[slot.record.bounds.min,slot.record.bounds.max]);
                certified_milling_face(stock,&step.measure,occupied).map(|_|())
            });
`+result);
    const failed=s.split("\n").find(x=>x.includes("state==StepState::Failed")&&x.includes("FinishingBoothSprayFan")&&x.includes("consumer=None"));
    return once(s,failed,once(failed,"ProcessMeasure::FinishingBoothSprayFan { .. }","ProcessMeasure::FinishingBoothSprayFan { .. } | ProcessMeasure::MillingMachineFaceMill { .. }"));
});

await edit(inf+"/🌳tree/📍️placement/🦀️.rs",s=>{
    const imported=s.split("\n").find(x=>x.startsWith("use semio_s_artifact_process_process3d_machine_planning::recipe_adapters::"));
    s=once(s,imported,use+"\n"+imported);
    const marker="/// 🔫️ Binds a spray fan to the live supported timber top and its prior coats.";
    return once(s,marker,`/// 🧲️ Binds the indexed face-milling passes to the selected certified steel top.
pub fn milling_face_placement_at(
    scene:&ProcessWorkingScene,cursor:usize,input:&str,mut measure:ProcessMeasure,pointer:[f64;3],
)->Result<(ProcessMeasure,crate::milling_face::Plan),BrepError>{
    ProcessPreviewReplay::shared(|preview|{
        let result=preview.replay_at(scene,Some(cursor)).and_then(|tree|{
            tree.require_no_failure()?;
            let member=tree.leaves().find(|p|p.id==input)
                .ok_or_else(||BrepError::InvalidInput("face mill needs a live stock member".into()))?;
            let Some((StockMaterial::MildSteel,[lo,hi]))=member.certified_stock() else{
                return Err(BrepError::InvalidInput("face mill needs certified mild steel".into()));
            };
            let tolerance=(8.0*f32::EPSILON as f64*hi[2].abs().max(1.0)).min((hi[2]-lo[2])*0.001);
            if !pointer.into_iter().all(f64::is_finite)||(pointer[2]-hi[2]).abs()>tolerance
                ||(0..2).any(|axis|pointer[axis]<lo[axis]||pointer[axis]>hi[axis]){
                return Err(BrepError::InvalidInput("select the certified steel top face".into()));
            }
            let ProcessMeasure::MillingMachineFaceMill{datum,..}=&mut measure else{
                return Err(BrepError::InvalidInput("expected milling machine face mill".into()));
            };
            *datum=[pointer[0],pointer[1],hi[2]];
            let occupied=tree.leaves().filter(|p|p.id!=input).map(|p|p.bounds());
            let plan=certified_milling_face(member.certified_stock(),&measure,occupied)
                .map_err(|reason|BrepError::InvalidInput(reason.into()))?;
            Ok((measure,plan))
        });
        preview.retire_unreferenced();
        result
    })
}
`+marker);
});

for(const [path,,value] of edits){
    assert(Buffer.byteLength(resolve(path))<=256,path);
    const fmt=Bun.spawnSync([process.env.SEMIO_PLACEMENT_RUSTFMT??Bun.which("rustfmt"),"--edition","2024","--config","skip_children=true","--emit","stdout"],{
        stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe",
    });
    assert.equal(fmt.exitCode,0,path+" "+fmt.stderr.toString());
}
export const plannedEdits=edits;
console.log("Milling Machine Face Mill certified box replay staged across "+edits.length+" guarded paths.");
