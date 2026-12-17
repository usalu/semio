import assert from "node:assert/strict";
import {resolve} from "node:path";
const artifact="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d";
const inf=artifact+"/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences";
const cut=artifact+"/🔨️modules/🪚️cut-planning",mp=inf+"/🛠️machine-planning";
const prefix=globalThis.waterjetPierceReplayPrefix,edits=[];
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
const recipe=Object.keys((await Bun.file(import.meta.dir+"/robotic-waterjet-pierce.json").json()).nozzle)
    .map(field=>field.replace(/[A-Z]/g,c=>"_"+c.toLowerCase()));
const witness=["bed_min","bed_max","catcher_min","catcher_max","left_support_min","left_support_max","right_support_min","right_support_max","water_level","caught","abrasive_ready","breakthrough_observed"];
const kind="RoboticWaterjetPierce";
await add(cut+"/💧️waterjet-pierce/🦀️.rs",await Bun.file(import.meta.dir+"/robotic-waterjet-pierce.rs").text());
await edit(cut+"/🦀️.rs",s=>once(s,"pub mod edge_chamfer;","pub mod edge_chamfer;\n#[path = \"💧️waterjet-pierce/🦀️.rs\"]\npub mod waterjet_pierce;"));
await edit(mp+"/🦀️.rs",s=>once(s,"pub use process3d_cut_plans::{hollow_chisel_mortiser,milling_face,edge_chamfer};",
    "pub use process3d_cut_plans::{hollow_chisel_mortiser,milling_face,edge_chamfer,waterjet_pierce};"));
await edit(mp+"/🪚️recipe-adapters/🦀️.rs",s=>s.trimEnd()+`

/// ⛲️ Proves a complete waterjet breakthrough on a certified aligned steel sheet.
pub fn certified_waterjet_pierce(
    stock:Option<(StockMaterial,[[f64;3];2])>,measure:&ProcessMeasure,
    occupied:impl IntoIterator<Item=[[f64;3];2]>,
)->Result<crate::waterjet_pierce::Plan,&'static str>{
    use crate::waterjet_pierce::{Nozzle,Witness,plan};
    let Some((StockMaterial::MildSteel,bounds))=stock else{return Err("waterjet pierce needs certified mild steel")};
    let ProcessMeasure::${kind}{${["datum","axis",...recipe,...witness].join(",")}}=measure
        else{return Err("expected robotic waterjet pierce")};
    let nozzle=Nozzle{${recipe.map(field=>field+":*"+field).join(",")}};
    let witness=Witness{bed:[*bed_min,*bed_max],catcher:[*catcher_min,*catcher_max],
        left_support:[*left_support_min,*left_support_max],right_support:[*right_support_min,*right_support_max],
        water_level:*water_level,caught:*caught,abrasive_ready:*abrasive_ready,breakthrough_observed:*breakthrough_observed};
    plan(bounds,true,*datum,*axis,nozzle,witness,&occupied.into_iter().collect::<Vec<_>>())
}
`);
function exportPlan(s){
    const row=s.split("\n").find(l=>l.startsWith("pub use semio_s_artifact_process_process3d_machine_planning::{"));
    return once(s,row,once(row,"edge_chamfer,","edge_chamfer,waterjet_pierce,"));
}
await edit(artifact+"/🔨️modules/🌳️replay-core/🦀️.rs",exportPlan);
await edit(inf+"/🦀️.rs",s=>{
    s=exportPlan(s);
    s=once(s,"pub use evaluation::edge_chamfer_placement_at;","pub use evaluation::{edge_chamfer_placement_at,waterjet_pierce_placement_at};");
    const anchor="//#endregion 🔖️CapabilityValidation";
    return once(s,anchor,`/// 🎚️ Reports the actual live support plane and interior distance for piercing.
pub fn waterjet_pierce_rule_context(plan:&waterjet_pierce::Plan,stock:[[f64;3];2])->ValidationContext{
    let [lo,hi]=stock;
    let [x,y,_]=plan.centers[0];
    ValidationContext{
        stock_width:hi[0]-lo[0],stock_depth:hi[1]-lo[1],stock_height:hi[2]-lo[2],
        placement:Some(PlacementContext{edge_distance:(x-lo[0]).min(hi[0]-x).min(y-lo[1]).min(hi[1]-y)}),
    }
}
`+anchor);
});
await edit(inf+"/🌳tree/🦀️.rs",s=>once(s,"    DeburringMachineEdgeChamfer,","    DeburringMachineEdgeChamfer,\n    "+kind+","));
const adapter="certified_waterjet_pierce";
await edit(inf+"/🌳tree/🧮️evaluation/🦀️.rs",s=>{
    const imported=s.split("\n").find(x=>x.startsWith("use semio_s_artifact_process_process3d_machine_planning::recipe_adapters::"));
    s=once(s,imported,"use semio_s_artifact_process_process3d_machine_planning::recipe_adapters::"+adapter+";\n"+imported);
    const cut="    if matches!(measure,ProcessMeasure::DeburringMachineEdgeChamfer{..}){";
    s=once(s,cut,`    if matches!(measure,ProcessMeasure::${kind}{..}){
        if !origin.is_some_and(|o|o.machine_id=="waterjet"&&o.capability_id=="pierce"){
            return Err(BrepError::InvalidInput("waterjet pierce requires its robotic waterjet capability".into()));
        }
        let stock=input.certified_stock.map(|m|(m,[input.bounds.min,input.bounds.max]));
        let plan=certified_waterjet_pierce(stock,measure,std::iter::empty()).map_err(|why|BrepError::InvalidInput(why.into()))?;
        let width=input.bounds.max[0]-input.bounds.min[0];
        let depth=input.bounds.max[1]-input.bounds.min[1];
        let height=input.bounds.max[2]-input.bounds.min[2];
        let expected=width*depth*height;
        let tolerance=1e-12_f64.max(expected*1e-8);
        if (input.volume-expected).abs()>tolerance{
            return Err(BrepError::Operation("waterjet pierce input volume differs from certified steel".into()));
        }
        let [entry,exit]=plan.radii;
        let handle=kernel.top_entry_tapered_bore_sync(&input.handle,plan.centers[0],entry,exit)?;
        let result=record_of(kernel,handle.clone(),input.material);
        let output=match result{
            Ok(mut output) if (output.volume-(expected-plan.removed)).abs()<=tolerance=>{
                output.volume=expected-plan.removed;
                output
            }
            Ok(_)=>{kernel.dispose_sync(&handle);return Err(BrepError::Operation("waterjet pierce remaining volume differs from calibrated taper".into()));}
            Err(error)=>{kernel.dispose_sync(&handle);return Err(error);}
        };
        return Ok(StepResult{outputs:vec![output],component:None,failure:None});
    }
`+cut);
    const tag="        ProcessMeasure::DeburringMachineEdgeChamfer { .. } => TreeMeasureKind::DeburringMachineEdgeChamfer,";
    s=once(s,tag,tag+"\n        ProcessMeasure::"+kind+" { .. } => TreeMeasureKind::"+kind+",");
    const failure="            let result = if let Err(reason) = validation {";
    s=once(s,failure,`            let validation=validation.and_then(|()|{
                if !matches!(step.measure,ProcessMeasure::${kind}{..}){return Ok(());}
                let stock=input_record.certified_stock.map(|m|(m,[input_record.bounds.min,input_record.bounds.max]));
                let occupied=assembly.slots.iter().enumerate().filter(|(index,slot)|*index!=input&&slot.consumer.is_none())
                    .map(|(_,slot)|[slot.record.bounds.min,slot.record.bounds.max]);
                certified_waterjet_pierce(stock,&step.measure,occupied).map(|_|())
            });
`+failure);
    const failed=s.split("\n").find(x=>x.includes("state==StepState::Failed")&&x.includes("DeburringMachineEdgeChamfer")&&x.includes("consumer=None"));
    return once(s,failed,once(failed,"ProcessMeasure::DeburringMachineEdgeChamfer { .. }","ProcessMeasure::DeburringMachineEdgeChamfer { .. } | ProcessMeasure::"+kind+" { .. }"));
});
await edit(inf+"/🌳tree/📍️placement/🦀️.rs",s=>{
    const imported=s.split("\n").find(x=>x.startsWith("use semio_s_artifact_process_process3d_machine_planning::recipe_adapters::"));
    s=once(s,imported,"use semio_s_artifact_process_process3d_machine_planning::recipe_adapters::"+adapter+";\n"+imported);
    const marker="/// 🔫️ Binds a spray fan to the live supported timber top and its prior coats.";
    return once(s,marker,`/// 💧️ Places a stationary waterjet on the real selected top with the recorded catch bed.
pub fn waterjet_pierce_placement_at(
    scene:&ProcessWorkingScene,cursor:usize,input:&str,mut measure:ProcessMeasure,pointer:[f64;3],
)->Result<(ProcessMeasure,crate::waterjet_pierce::Plan,[[f64;3];2]),BrepError>{
    ProcessPreviewReplay::shared(|preview|{
        let result=preview.replay_at(scene,Some(cursor)).and_then(|tree|{
            tree.require_no_failure()?;
            let member=tree.leaves().find(|p|p.id==input)
                .ok_or_else(||BrepError::InvalidInput("waterjet pierce needs a live stock member".into()))?;
            let Some((StockMaterial::MildSteel,[lo,hi]))=member.certified_stock() else{
                return Err(BrepError::InvalidInput("waterjet pierce needs certified mild steel".into()));
            };
            let tolerance=(8.0*f32::EPSILON as f64*hi[2].abs().max(1.0)).min((hi[2]-lo[2])*0.001);
            if !pointer.into_iter().all(f64::is_finite)||(pointer[2]-hi[2]).abs()>tolerance{
                return Err(BrepError::InvalidInput("select the certified steel top face".into()));
            }
            let ProcessMeasure::${kind}{datum,axis,..}=&mut measure else{
                return Err(BrepError::InvalidInput("expected robotic waterjet pierce".into()));
            };
            if *axis!=[0.,0.,-1.]{
                return Err(BrepError::InvalidInput("waterjet pierce requires the installed vertical axis".into()));
            }
            *datum=[pointer[0],pointer[1],hi[2]];
            let occupied=tree.leaves().filter(|p|p.id!=input).map(|p|p.bounds());
            let plan=certified_waterjet_pierce(member.certified_stock(),&measure,occupied)
                .map_err(|reason|BrepError::InvalidInput(reason.into()))?;
            Ok((measure,plan,[lo,hi]))
        });
        preview.retire_unreferenced();
        result
    })
}
`+marker);
});
for(const [path,,value] of edits){
    assert(Array.from(resolve(path)).length<=256,path);
    const fmt=Bun.spawnSync([process.env.SEMIO_PLACEMENT_RUSTFMT??Bun.which("rustfmt"),"--edition","2024","--config","skip_children=true","--emit","stdout"],{
        stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe",
    });
    assert.equal(fmt.exitCode,0,path+" "+fmt.stderr.toString());
}
export const plannedEdits=edits;
console.log("Waterjet Pierce guarded replay over "+edits.length+" paths.");
