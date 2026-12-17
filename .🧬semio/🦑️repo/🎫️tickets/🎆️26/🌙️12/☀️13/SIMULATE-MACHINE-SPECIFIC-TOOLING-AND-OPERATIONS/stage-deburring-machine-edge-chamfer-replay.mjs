import assert from "node:assert/strict";
import {resolve} from "node:path";
const artifact="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d";
const inf=artifact+"/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences";
const cut=artifact+"/🔨️modules/🪚️cut-planning",mp=inf+"/🛠️machine-planning";
const prefix=globalThis.deburringEdgeReplayPrefix,edits=[];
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

await add(cut+"/🔷️edge-chamfer/🦀️.rs",await Bun.file(import.meta.dir+"/deburring-machine-edge-chamfer.rs").text());
await edit(cut+"/🦀️.rs",s=>once(s,"pub mod hollow_chisel_mortiser;","pub mod hollow_chisel_mortiser;\n#[path = \"🔷️edge-chamfer/🦀️.rs\"]\npub mod edge_chamfer;"));
await edit(mp+"/🦀️.rs",s=>once(s,"pub use process3d_cut_plans::{hollow_chisel_mortiser,milling_face};","pub use process3d_cut_plans::{hollow_chisel_mortiser,milling_face,edge_chamfer};"));
await edit(mp+"/🪚️recipe-adapters/🦀️.rs",s=>s.trimEnd()+`

/// 🔷️ Proves a complete guarded edge pass on a certified aligned steel sheet.
pub fn certified_edge_chamfer(
    stock:Option<(StockMaterial,[[f64;3];2])>,measure:&ProcessMeasure,
    occupied:impl IntoIterator<Item=[[f64;3];2]>,
)->Result<crate::edge_chamfer::Plan,&'static str>{
    use crate::edge_chamfer::{Side,Tool,Witness,plan};
    let Some((StockMaterial::MildSteel,bounds))=stock else{return Err("edge chamfer needs certified mild steel")};
    let ProcessMeasure::DeburringMachineEdgeChamfer{
        chamfer_width,chamfer_depth,edge_length,face_radius,face_thickness,guard_radius,guard_setback,guard_depth,
        entry_clearance,minimum_tilt,maximum_tilt,feed_speed,spindle_hz,datum,outward_axis,support_min,support_max,
        travel_min,travel_max,locked,guarded,extraction_confirmed,
    }=measure else{return Err("expected deburring machine edge chamfer")};
    let side=match *outward_axis{
        [-1.,0.,0.]=>Side::MinX,[1.,0.,0.]=>Side::MaxX,[0.,-1.,0.]=>Side::MinY,[0.,1.,0.]=>Side::MaxY,
        _=>return Err("select one certified exterior edge"),
    };
    let tool=Tool{
        chamfer_width:*chamfer_width,chamfer_depth:*chamfer_depth,edge_length:*edge_length,
        face_radius:*face_radius,face_thickness:*face_thickness,guard_radius:*guard_radius,guard_setback:*guard_setback,
        guard_depth:*guard_depth,entry_clearance:*entry_clearance,minimum_tilt:*minimum_tilt,maximum_tilt:*maximum_tilt,
        feed_speed:*feed_speed,spindle_hz:*spindle_hz,
    };
    let witness=Witness{support:[*support_min,*support_max],travel:[*travel_min,*travel_max],
        locked:*locked,guarded:*guarded,extraction_confirmed:*extraction_confirmed};
    plan(bounds,true,side,*datum,tool,witness,&occupied.into_iter().collect::<Vec<_>>())
}

/// 🟦️ Extrudes the exact five-sided retained section in the selected steel member's local frame.
pub fn edge_chamfer_remainder(kernel:&mut Brep,plan:&crate::edge_chamfer::Plan)
    ->Result<(semio_framework_3d_brep_engine::GeometryHandle,f64),semio_framework_3d_brep_engine::BrepError>{
    use semio_framework_3d_brep_engine::BrepError;
    let [origin,_]=plan.stock;
    let section=plan.retained_section.map(|p|std::array::from_fn(|i|p[i]-origin[i]));
    let face=kernel.planar_face_from_points_sync(&section)?;
    let local=kernel.extrude_sync(&face,plan.extrusion_axis,plan.extrusion_length);
    kernel.dispose_sync(&face);
    let local=local?;
    let result=(||{
        kernel.validate_gate_sync(&local).map_err(|_|BrepError::Operation("edge chamfer retained boundary is not closed".into()))?;
        let volume=kernel.precise_volume_sync(&local)?;
        if (volume-plan.retained).abs()>1e-12_f64.max(plan.retained*1e-8){
            return Err(BrepError::Operation("edge chamfer has an unexpected remaining volume".into()));
        }
        Ok((kernel.translate_sync(&local,origin)?,volume))
    })();
    kernel.dispose_sync(&local);
    result
}
`);

function exportPlan(s){
    const row=s.split("\n").find(l=>l.startsWith("pub use semio_s_artifact_process_process3d_machine_planning::{"));
    return once(s,row,once(row,"rotary_chisel,","rotary_chisel,edge_chamfer,"));
}
await edit(artifact+"/🔨️modules/🌳️replay-core/🦀️.rs",exportPlan);
await edit(inf+"/🦀️.rs",s=>{
    s=exportPlan(s);
    s=once(s,"pub use evaluation::{","pub use evaluation::edge_chamfer_placement_at;\npub use evaluation::{");
    const anchor="//#endregion 🔖️CapabilityValidation";
    return once(s,anchor,`/// 📏️ Reports the actual selected stock dimensions and its exterior edge.
pub fn edge_chamfer_rule_context(plan:&edge_chamfer::Plan)->ValidationContext{
    let [lo,hi]=plan.stock;
    ValidationContext{
        stock_width:hi[0]-lo[0],stock_depth:hi[1]-lo[1],stock_height:hi[2]-lo[2],
        placement:Some(PlacementContext{edge_distance:0.0}),
    }
}
`+anchor);
});
await edit(inf+"/🌳tree/🦀️.rs",s=>once(s,"    MillingMachineFaceMill,","    MillingMachineFaceMill,\n    DeburringMachineEdgeChamfer,"));
const use="use semio_s_artifact_process_process3d_machine_planning::recipe_adapters::{certified_edge_chamfer,edge_chamfer_remainder};";
await edit(inf+"/🌳tree/🧮️evaluation/🦀️.rs",s=>{
    const imported=s.split("\n").find(x=>x.startsWith("use semio_s_artifact_process_process3d_machine_planning::recipe_adapters::"));
    s=once(s,imported,use+"\n"+imported);
    const cut="    if matches!(measure,ProcessMeasure::MillingMachineFaceMill{..}) {";
    s=once(s,cut,`    if matches!(measure,ProcessMeasure::DeburringMachineEdgeChamfer{..}){
        if !origin.is_some_and(|o|o.machine_id=="deburringMachine"&&o.capability_id=="chamferEdge"){
            return Err(BrepError::InvalidInput("edge chamfer requires its deburring machine capability".into()));
        }
        let stock=input.certified_stock.map(|m|(m,[input.bounds.min,input.bounds.max]));
        let plan=certified_edge_chamfer(stock,measure,std::iter::empty()).map_err(|why|BrepError::InvalidInput(why.into()))?;
        let expected=plan.retained+plan.removed;
        if (input.volume-expected).abs()>1e-12_f64.max(expected*1e-8){
            return Err(BrepError::Operation("edge chamfer input volume differs from certified steel".into()));
        }
        let (handle,volume)=edge_chamfer_remainder(kernel,&plan)?;
        let mut output=match record_of(kernel,handle.clone(),input.material){
            Ok(output)=>output,Err(error)=>{kernel.dispose_sync(&handle);return Err(error);}
        };
        output.volume=volume;
        return Ok(StepResult{outputs:vec![output],component:None,failure:None});
    }
`+cut);
    const kind="        ProcessMeasure::MillingMachineFaceMill { .. } => TreeMeasureKind::MillingMachineFaceMill,";
    s=once(s,kind,kind+"\n        ProcessMeasure::DeburringMachineEdgeChamfer { .. } => TreeMeasureKind::DeburringMachineEdgeChamfer,");
    const result="            let result = if let Err(reason) = validation {";
    s=once(s,result,`            let validation=validation.and_then(|()|{
                if !matches!(step.measure,ProcessMeasure::DeburringMachineEdgeChamfer{..}){return Ok(());}
                let stock=input_record.certified_stock.map(|m|(m,[input_record.bounds.min,input_record.bounds.max]));
                let occupied=assembly.slots.iter().enumerate().filter(|(index,slot)|*index!=input&&slot.consumer.is_none())
                    .map(|(_,slot)|[slot.record.bounds.min,slot.record.bounds.max]);
                certified_edge_chamfer(stock,&step.measure,occupied).map(|_|())
            });
`+result);
    const failed=s.split("\n").find(x=>x.includes("state==StepState::Failed")&&x.includes("MillingMachineFaceMill")&&x.includes("consumer=None"));
    return once(s,failed,once(failed,"ProcessMeasure::MillingMachineFaceMill { .. }","ProcessMeasure::MillingMachineFaceMill { .. } | ProcessMeasure::DeburringMachineEdgeChamfer { .. }"));
});
await edit(inf+"/🌳tree/📍️placement/🦀️.rs",s=>{
    const imported=s.split("\n").find(x=>x.startsWith("use semio_s_artifact_process_process3d_machine_planning::recipe_adapters::"));
    s=once(s,imported,"use semio_s_artifact_process_process3d_machine_planning::recipe_adapters::certified_edge_chamfer;\n"+imported);
    const marker="/// 🔫️ Binds a spray fan to the live supported timber top and its prior coats.";
    return once(s,marker,`/// 📐️ Snaps a nearby pick to one actual exposed steel edge, with deliberate corner refusal.
pub fn edge_chamfer_placement_at(
    scene:&ProcessWorkingScene,cursor:usize,input:&str,mut measure:ProcessMeasure,pointer:[f64;3],
)->Result<(ProcessMeasure,crate::edge_chamfer::Plan),BrepError>{
    ProcessPreviewReplay::shared(|preview|{
        let result=preview.replay_at(scene,Some(cursor)).and_then(|tree|{
            tree.require_no_failure()?;
            let member=tree.leaves().find(|p|p.id==input)
                .ok_or_else(||BrepError::InvalidInput("edge chamfer needs a live stock member".into()))?;
            let Some((StockMaterial::MildSteel,[lo,hi]))=member.certified_stock() else{
                return Err(BrepError::InvalidInput("edge chamfer needs certified mild steel".into()));
            };
            let tolerance=(8.0*f32::EPSILON as f64*hi[2].abs().max(1.0)).min((hi[2]-lo[2])*0.001);
            if !pointer.into_iter().all(f64::is_finite)||(pointer[2]-hi[2]).abs()>tolerance{
                return Err(BrepError::InvalidInput("select the certified steel top edge".into()));
            }
            let ProcessMeasure::DeburringMachineEdgeChamfer{chamfer_width,datum,outward_axis,..}=&mut measure else{
                return Err(BrepError::InvalidInput("expected deburring machine edge chamfer".into()));
            };
            let max_hit=chamfer_width.min(0.002);
            let faces=[(0,lo[0],[-1.,0.,0.]),(0,hi[0],[1.,0.,0.]),(1,lo[1],[0.,-1.,0.]),(1,hi[1],[0.,1.,0.])];
            let mut matching=faces.into_iter().filter(|(axis,edge,_)|{
                let along=1-*axis;
                (pointer[*axis]-edge).abs()<=max_hit&&pointer[along]>=lo[along]&&pointer[along]<=hi[along]
            });
            let Some((axis,edge,normal))=matching.next() else{return Err(BrepError::InvalidInput("pick an exposed exterior edge".into()))};
            if matching.next().is_some(){return Err(BrepError::InvalidInput("pick away from the corner to select one edge".into()));}
            *datum=[pointer[0],pointer[1],hi[2]];
            datum[axis]=edge;
            *outward_axis=normal;
            let occupied=tree.leaves().filter(|p|p.id!=input).map(|p|p.bounds());
            let plan=certified_edge_chamfer(member.certified_stock(),&measure,occupied)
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
console.log("Deburring Machine edge chamfer closed prismatic BRep and selected-edge replay staged across "+edits.length+" guarded paths.");
