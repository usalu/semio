import assert from "node:assert/strict";
import {resolve} from "node:path";
const artifact="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d";
const inf=artifact+"/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences";
const cut=artifact+"/🔨️modules/🪚️cut-planning",mp=inf+"/🛠️machine-planning";
const prefix=globalThis.rotaryChiselReplayPrefix,edits=[];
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

await add(cut+"/🪨️rotary-chisel/🦀️.rs",await Bun.file(import.meta.dir+"/rotary-hammer-chisel-channel-planner.rs").text());
await edit(cut+"/🦀️.rs",s=>once(s,"pub mod hollow_chisel_mortiser;","pub mod hollow_chisel_mortiser;\n#[path = \"🪨️rotary-chisel/🦀️.rs\"]\npub mod rotary_chisel;"));
await edit(mp+"/🦀️.rs",s=>once(s,"pub use process3d_cut_plans::rotary_hammer;","pub use process3d_cut_plans::{rotary_hammer,rotary_chisel};"));
await edit(mp+"/🪚️recipe-adapters/🦀️.rs",s=>s.trimEnd()+`

/// 🧱️ Proves indexed flat-chisel hits against certified cured concrete and live occupancy.
pub fn certified_rotary_chisel(
    stock:Option<(StockMaterial,[[f64;3];2])>,measure:&ProcessMeasure,
    occupied:impl IntoIterator<Item=[[f64;3];2]>,
)->Result<crate::rotary_chisel::Plan,&'static str>{
    use crate::rotary_chisel::{Support,Tool,plan};
    let Some((StockMaterial::Concrete,bounds))=stock else{return Err("rotary chisel needs certified cured concrete")};
    let ProcessMeasure::RotaryHammerChiselChannel{
        slot_width,slot_length,slot_depth,blade_thickness,wedge_height,shank_radius,usable_length,max_strike_depth,
        strike_pitch,feed_travel,minimum_web,minimum_edge,approach,guard_radius,guard_height,body_size,body_offset,
        start,end,axis,platform_min,platform_max,supported,extraction_confirmed,
    }=measure else{return Err("expected rotary hammer chisel channel")};
    let tool=Tool{
        slot_width:*slot_width,slot_length:*slot_length,slot_depth:*slot_depth,blade_thickness:*blade_thickness,
        wedge_height:*wedge_height,shank_radius:*shank_radius,usable_length:*usable_length,max_strike_depth:*max_strike_depth,
        strike_pitch:*strike_pitch,feed_travel:*feed_travel,minimum_web:*minimum_web,minimum_edge:*minimum_edge,
        approach:*approach,guard_radius:*guard_radius,guard_height:*guard_height,body_size:*body_size,body_offset:*body_offset,
    };
    let support=Support{platform:[*platform_min,*platform_max],supported:*supported,extraction_confirmed:*extraction_confirmed};
    plan(bounds,true,*start,*end,*axis,tool,support,&occupied.into_iter().collect::<Vec<_>>())
}
`);
function exportPlan(s){
    const row=s.split("\n").find(l=>l.startsWith("pub use semio_s_artifact_process_process3d_machine_planning::{"));
    return once(s,row,once(row,"rotary_hammer,","rotary_hammer,rotary_chisel,"));
}
await edit(artifact+"/🔨️modules/🌳️replay-core/🦀️.rs",exportPlan);
await edit(inf+"/🦀️.rs",s=>{
    s=exportPlan(s);
    s=once(s,"pub use evaluation::{","pub use evaluation::rotary_chisel_placement_at;\npub use evaluation::{");
    const anchor="//#endregion 🔖️CapabilityValidation";
    return once(s,anchor,`/// 📏️ Reports the actual point-to-edge clearance of the flat chisel channel.
pub fn rotary_chisel_rule_context(plan:&rotary_chisel::Plan)->ValidationContext{
    let [lo,hi]=plan.stock;
    let [a,b]=plan.blade;
    ValidationContext{
        stock_width:hi[0]-lo[0],stock_depth:hi[1]-lo[1],stock_height:hi[2]-lo[2],
        placement:Some(PlacementContext{edge_distance:(0..2).map(|i|(a[i]-lo[i]).min(hi[i]-b[i])).fold(f64::INFINITY,f64::min)}),
    }
}
`+anchor);
});
await edit(inf+"/🌳tree/🦀️.rs",s=>once(s,"    RotaryHammerAnchorBore,","    RotaryHammerAnchorBore,\n    RotaryHammerChiselChannel,"));
const use="use semio_s_artifact_process_process3d_machine_planning::recipe_adapters::certified_rotary_chisel;";
await edit(inf+"/🌳tree/🧮️evaluation/🦀️.rs",s=>{
    const imported=s.split("\n").find(x=>x.startsWith("use semio_s_artifact_process_process3d_machine_planning::recipe_adapters::"));
    s=once(s,imported,use+"\n"+imported);
    const helper="fn certified_box_outputs(";
    s=once(s,helper,`/// 🧰️ Subtracts a stock-local rectangular cavity open only to the certified top face.
fn certified_top_rectangular_cut(
    kernel:&mut Brep,input:&PieceRecord,[lo,hi]:[[f64;3];2],escape:f64,removed:f64,
)->Result<StepResult,BrepError>{
    let origin=input.bounds.min;
    let mut temporary=Vec::new();
    let result=(||{
        let local=kernel.translate_sync(&input.handle,origin.map(|v|-v))?;
        temporary.push(local.clone());
        let before=kernel.precise_volume_sync(&local)?;
        let tool=kernel.box_prim_sync(hi[0]-lo[0],hi[1]-lo[1],hi[2]-lo[2]+escape)?;
        temporary.push(tool.clone());
        let cutter=kernel.translate_sync(&tool,std::array::from_fn(|i|lo[i]-origin[i]))?;
        temporary.push(cutter.clone());
        let cut=kernel.compound_cut_sync(&local,&[cutter])?;
        temporary.push(cut.clone());
        kernel.validate_gate_sync(&cut).map_err(|_|BrepError::Operation("rectangular cavity did not produce a closed boundary".into()))?;
        let after=kernel.precise_volume_sync(&cut)?;
        let displacement=before-after;
        if !displacement.is_finite()||(displacement-removed).abs()>1e-12_f64.max(removed*1e-5){
            return Err(BrepError::Operation("rectangular cavity differs from the planned removal".into()));
        }
        Ok((kernel.translate_sync(&cut,origin)?,after))
    })();
    for object in temporary{kernel.dispose_sync(&object);}
    let (handle,volume)=result?;
    let mut output=match record_of(kernel,handle.clone(),input.material){
        Ok(output)=>output,
        Err(error)=>{kernel.dispose_sync(&handle);return Err(error);}
    };
    output.volume=volume;
    Ok(StepResult{outputs:vec![output],component:None,failure:None})
}

`+helper);
    const mortarStart=s.indexOf("        let origin=input.bounds.min;let [lo,hi]=plan.cut;let mut temporary=Vec::new();");
    const mortarEnd=s.indexOf("\n    }",mortarStart);
    assert(mortarStart>0&&mortarEnd>mortarStart&&s.slice(mortarStart,mortarEnd).includes("mortiser removed an unexpected volume"));
    s=s.slice(0,mortarStart)+"        return certified_top_rectangular_cut(kernel,input,plan.cut,*approach,plan.removed_volume);"+s.slice(mortarEnd);
    const bor="    if let ProcessMeasure::RotaryHammerAnchorBore { radius,tip_length,datum,.. }=measure {";
    s=once(s,bor,`    if let ProcessMeasure::RotaryHammerChiselChannel{slot_width,approach,..}=measure {
        if !origin.is_some_and(|o|o.machine_id=="rotaryHammer"&&o.capability_id=="chiselChannel"){
            return Err(BrepError::InvalidInput("chisel channel requires its rotary hammer capability".into()));
        }
        let stock=input.certified_stock.map(|m|(m,[input.bounds.min,input.bounds.max]));
        let plan=certified_rotary_chisel(stock,measure,std::iter::empty()).map_err(|why|BrepError::InvalidInput(why.into()))?;
        let y=plan.start[1];
        let cut=[[plan.start[0],y-slot_width/2.,plan.floor],[plan.end[0],y+slot_width/2.,plan.stock[1][2]]];
        return certified_top_rectangular_cut(kernel,input,cut,*approach,plan.removed);
    }
`+bor);
    const kind="        ProcessMeasure::RotaryHammerAnchorBore { .. } => TreeMeasureKind::RotaryHammerAnchorBore,";
    s=once(s,kind,kind+"\n        ProcessMeasure::RotaryHammerChiselChannel { .. } => TreeMeasureKind::RotaryHammerChiselChannel,");
    const result="            let result = if let Err(reason) = validation {";
    s=once(s,result,`            let validation=validation.and_then(|()|{
                if !matches!(step.measure,ProcessMeasure::RotaryHammerChiselChannel{..}){return Ok(());}
                let stock=input_record.certified_stock.map(|m|(m,[input_record.bounds.min,input_record.bounds.max]));
                let occupied=assembly.slots.iter().enumerate().filter(|(index,slot)|*index!=input&&slot.consumer.is_none())
                    .map(|(_,slot)|[slot.record.bounds.min,slot.record.bounds.max]);
                certified_rotary_chisel(stock,&step.measure,occupied).map(|_|())
            });
`+result);
    const failed=s.split("\n").find(x=>x.includes("state==StepState::Failed")&&x.includes("RotaryHammerAnchorBore")&&x.includes("consumer=None"));
    return once(s,failed,once(failed,"ProcessMeasure::RotaryHammerAnchorBore { .. }","ProcessMeasure::RotaryHammerAnchorBore { .. } | ProcessMeasure::RotaryHammerChiselChannel { .. }"));
});
await edit(inf+"/🌳tree/📍️placement/🦀️.rs",s=>{
    const imported=s.split("\n").find(x=>x.startsWith("use semio_s_artifact_process_process3d_machine_planning::recipe_adapters::"));
    s=once(s,imported,use+"\n"+imported);
    const marker="/// 🔫️ Binds a spray fan to the live supported timber top and its prior coats.";
    return once(s,marker,`/// 🔨️ Binds the beginning of a positive-X flat-chisel channel to the selected cured slab top.
pub fn rotary_chisel_placement_at(
    scene:&ProcessWorkingScene,cursor:usize,input:&str,mut measure:ProcessMeasure,pointer:[f64;3],
)->Result<(ProcessMeasure,crate::rotary_chisel::Plan),BrepError>{
    ProcessPreviewReplay::shared(|preview|{
        let result=preview.replay_at(scene,Some(cursor)).and_then(|tree|{
            tree.require_no_failure()?;
            let member=tree.leaves().find(|p|p.id==input)
                .ok_or_else(||BrepError::InvalidInput("rotary chisel needs a live stock member".into()))?;
            let Some((StockMaterial::Concrete,[lo,hi]))=member.certified_stock() else{
                return Err(BrepError::InvalidInput("rotary chisel needs certified cured concrete".into()));
            };
            let tolerance=(8.0*f32::EPSILON as f64*hi[2].abs().max(1.0)).min((hi[2]-lo[2])*0.001);
            if !pointer.into_iter().all(f64::is_finite)||(pointer[2]-hi[2]).abs()>tolerance
                ||(0..2).any(|axis|pointer[axis]<lo[axis]||pointer[axis]>hi[axis]){
                return Err(BrepError::InvalidInput("select the cured slab top face".into()));
            }
            let ProcessMeasure::RotaryHammerChiselChannel{slot_length,start,end,axis,..}=&mut measure else{
                return Err(BrepError::InvalidInput("expected rotary hammer chisel channel".into()));
            };
            *start=[pointer[0],pointer[1],hi[2]];
            *end=[pointer[0]+*slot_length,pointer[1],hi[2]];
            *axis=[0.,0.,-1.];
            let occupied=tree.leaves().filter(|p|p.id!=input).map(|p|p.bounds());
            let plan=certified_rotary_chisel(member.certified_stock(),&measure,occupied)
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
console.log("Rotary Hammer flat chisel: exact bounded cavity and selected slab replay staged across "+edits.length+" guarded paths.");
