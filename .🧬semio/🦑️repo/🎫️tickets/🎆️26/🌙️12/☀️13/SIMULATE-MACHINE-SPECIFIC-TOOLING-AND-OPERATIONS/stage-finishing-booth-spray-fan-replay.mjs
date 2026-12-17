import assert from "node:assert/strict";
import {resolve} from "node:path";

const artifact="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d";
const inf=artifact+"/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences";
const cut=artifact+"/🔨️modules/🪚️cut-planning", mp=inf+"/🛠️machine-planning";
const prefix=globalThis.finishingSprayReplayPrefix;
const edits=[];
const placementPath=inf+"/🌳tree/📍️placement/🦀️.rs";
const split=prefix?.has(placementPath);
const once=(text,anchor,replacement)=>{
    assert(anchor&&text.split(anchor).length===2,anchor);
    return text.replace(anchor,()=>replacement);
};
async function edit(path,rewrite) {
    const before=prefix?.get(path)??await Bun.file(path).text();
    edits.push([path,before,rewrite(before)]);
}
async function add(path,value) {
    assert(!prefix?.has(path)&&!await Bun.file(path).exists(),path);
    edits.push([path,null,value]);
}

await add(cut+"/🎨️spray-fan/🦀️.rs",await Bun.file(import.meta.dir+"/finishing-booth-spray-fan.rs").text());
await edit(cut+"/🦀️.rs",s=>once(s,"pub mod hollow_chisel_mortiser;","pub mod hollow_chisel_mortiser;\n#[path = \"🎨️spray-fan/🦀️.rs\"]\npub mod finishing_spray;"));
await edit(mp+"/🦀️.rs",s=>once(s,"pub use process3d_cut_plans::hollow_chisel_mortiser;","pub use process3d_cut_plans::hollow_chisel_mortiser;\npub use process3d_cut_plans::finishing_spray;\n#[path = \"🎨️spray-fan/🦀️.rs\"]\npub mod finishing_spray_boundary;"));

await add(mp+"/🎨️spray-fan/🦀️.rs",`//! 🎨️ Certifies a dry film from measured booth, mask, nozzle and support evidence.
use crate::finishing_spray::{Bounds, Plan, Settings, Setup, SprayCoverage, film_footprint, plan, recoat_allowed};
use semio_s_artifact_process_process3d_records::document_records::{ProcessMeasure, StockMaterial};

/// 🫧️ Resolves the selected timber, prior coats and paired motion clearance before spray.
pub fn certified_finishing_spray(
    stock:Option<(StockMaterial,Bounds)>,
    measure:&ProcessMeasure,
    occupied:impl IntoIterator<Item=Bounds>,
    prior:&[SprayCoverage],
)->Result<Plan,&'static str>{
    let Some((StockMaterial::Timber,bounds))=stock else{return Err("spray finish needs certified timber")};
    let ProcessMeasure::FinishingBoothSprayFan{
        width,depth,film,recoat_time,surface_grit,booth_width,booth_depth,standoff,fan_angle,
        fan_depth,overlap,body_size,cup_size,gun_speed,datum,support_min,support_max,booth_min,
        booth_max,seconds_since_prior_coat,ventilated,mask_confirmed,surface_clean,
    }=measure else{return Err("expected finishing booth spray fan")};
    let settings=Settings{
        width:*width,depth:*depth,film:*film,recoat_time:*recoat_time,surface_grit:*surface_grit,
        booth_width:*booth_width,booth_depth:*booth_depth,standoff:*standoff,fan_angle:*fan_angle,
        fan_depth:*fan_depth,overlap:*overlap,body_size:*body_size,cup_size:*cup_size,gun_speed:*gun_speed,
    };
    let setup=Setup{
        ventilated:*ventilated,mask_confirmed:*mask_confirmed,surface_clean:*surface_clean,
        support:[*support_min,*support_max],booth:[*booth_min,*booth_max],
        prior_coat_overlaps:false,seconds_since_prior_coat:*seconds_since_prior_coat,
    };
    recoat_allowed(film_footprint(*datum,bounds[1][2],settings),*seconds_since_prior_coat,prior)
        .map_err(|_|"wait for the previous overlapping spray coat")?;
    plan(bounds,true,*datum,settings,setup,&occupied.into_iter().collect::<Vec<_>>())
}
`);

await edit(inf+"/🌳tree/🦀️.rs",s=>once(s,"    CuringCompoundSpray,","    CuringCompoundSpray,\n    FinishingBoothSprayFan,"));
await edit(inf+"/🦀️.rs",s=>{
    const use=s.split("\n").find(l=>l.startsWith("pub use semio_s_artifact_process_process3d_machine_planning::{"));
    s=once(s,use,once(use,"curing_compound,","curing_compound,finishing_spray,"));
    s=once(s,"curing_compound_plan_at,curing_compound_placement_at,","curing_compound_plan_at,curing_compound_placement_at,finishing_spray_placement_at,");
    const anchor="//#endregion 🔖️CapabilityValidation";
    return once(s,anchor,`/// 📏️ Reports booth mask clearance against the selected stock for authored rules.
pub fn finishing_spray_rule_context(plan:&finishing_spray::Plan)->ValidationContext{
    let [lo,hi]=plan.stock;
    let [a,b]=plan.mask_bounds;
    ValidationContext{
        stock_width:hi[0]-lo[0],stock_depth:hi[1]-lo[1],stock_height:hi[2]-lo[2],
        placement:Some(PlacementContext{edge_distance:(0..2).map(|i|(a[i]-lo[i]).min(hi[i]-b[i])).fold(f64::INFINITY,f64::min)}),
    }
}
`+anchor);
});

await edit(inf+"/🌳tree/🧮️evaluation/🦀️.rs",s=>{
    const importAnchor=s.split("\n").find(x=>x.startsWith("use semio_s_artifact_process_process3d_machine_planning::recipe_adapters::"));
    s=once(s,importAnchor,"use semio_s_artifact_process_process3d_machine_planning::finishing_spray_boundary::certified_finishing_spray;\n"+importAnchor);
    s=once(s,"    membrane_coats: Vec<crate::curing_compound::MembraneCoat>,","    membrane_coats: Vec<crate::curing_compound::MembraneCoat>,\n    spray_coats: Vec<crate::finishing_spray::SprayCoverage>,");
    const init="membrane_coats: Vec::new()";
    assert.equal(s.split(init).length,3);
    s=s.replaceAll(init,init+", spray_coats: Vec::new()");
    const moved="        moved.membrane_coats = input.membrane_coats.iter().map(|coat| coat.translated(offset)).collect();";
    s=once(s,moved,moved+"\n        moved.spray_coats = input.spray_coats.iter().map(|coat| coat.translated(offset)).collect();");
    for(const [name,value] of [["ReplayedPiece","record"],["ProcessedPiece","piece"]]){
        const ty="pub struct "+name+" {";
        s=once(s,ty,ty+"\n    pub spray_coats: Vec<crate::finishing_spray::SprayCoverage>,");
        const field="membrane_coats: "+value+".membrane_coats.clone()";
        s=once(s,field,field+", spray_coats: "+value+".spray_coats.clone()");
    }
    const cut="    if let ProcessMeasure::CuringCompoundSpray { delay, .. } = measure {";
    s=once(s,cut,`    if matches!(measure,ProcessMeasure::FinishingBoothSprayFan { .. }) {
        if !origin.is_some_and(|o|o.machine_id=="finishingBooth"&&o.capability_id=="sprayFinish"){
            return Err(BrepError::InvalidInput("spray finish needs its finishing booth capability".into()));
        }
        if input.spray_coats.len()>=128{
            return Err(BrepError::InvalidInput("too many modeled spray coats".into()));
        }
        let stock=input.certified_stock.map(|m|(m,[input.bounds.min,input.bounds.max]));
        let plan=certified_finishing_spray(stock,measure,std::iter::empty(),&input.spray_coats)
            .map_err(|reason|BrepError::InvalidInput(reason.into()))?;
        let expected=(0..3).map(|axis|plan.stock[1][axis]-plan.stock[0][axis]).product::<f64>();
        if (input.volume-expected).abs()>1e-12_f64.max(expected*1e-8){
            return Err(BrepError::Operation("spray finish needs the certified retained timber".into()));
        }
        let mut output=input.clone();
        output.spray_coats.push(crate::finishing_spray::SprayCoverage{
            film_bounds:plan.film_bounds,area:plan.area,film_volume:plan.film_volume,recoat_after:plan.recoat_after,
        });
        return Ok(StepResult{outputs:vec![output],component:None,failure:None});
    }
`+cut);
    const tree="        ProcessMeasure::CuringCompoundSpray { .. } => TreeMeasureKind::CuringCompoundSpray,";
    s=once(s,tree,tree+"\n        ProcessMeasure::FinishingBoothSprayFan { .. } => TreeMeasureKind::FinishingBoothSprayFan,");
    const result="            let result = if let Err(reason) = validation {";
    s=once(s,result,`            let validation=validation.and_then(|()|{
                if !matches!(step.measure,ProcessMeasure::FinishingBoothSprayFan{..}){return Ok(());}
                let stock=input_record.certified_stock.map(|m|(m,[input_record.bounds.min,input_record.bounds.max]));
                let occupied=assembly.slots.iter().enumerate().filter(|(index,slot)|*index!=input&&slot.consumer.is_none())
                    .map(|(_,slot)|[slot.record.bounds.min,slot.record.bounds.max]);
                certified_finishing_spray(stock,&step.measure,occupied,&input_record.spray_coats).map(|_|())
            });
`+result);
    const fail=s.split("\n").find(x=>x.includes("state==StepState::Failed")&&x.includes("CuringCompoundSpray")&&x.includes("consumer=None"));
    s=once(s,fail,once(fail,"ProcessMeasure::CuringCompoundSpray { .. }","ProcessMeasure::CuringCompoundSpray { .. } | ProcessMeasure::FinishingBoothSprayFan { .. }"));
    return split?s:installPlacement(s);
});
function installPlacement(s) {
    const placement="/// 🎯️ Snaps a top-face pick to live timber and validates the authored vacuum setup.";
    let body=`/// 🔫️ Binds a spray fan to the live supported timber top and its prior coats.
pub fn finishing_spray_placement_at(
    scene:&ProcessWorkingScene,cursor:usize,input:&str,mut measure:ProcessMeasure,pointer:[f64;3],
)->Result<(ProcessMeasure,crate::finishing_spray::Plan),BrepError>{
    ProcessPreviewReplay::shared(|preview|{
        let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree|{
            tree.require_no_failure()?;
            let member=tree.leaves().find(|p|p.id==input)
                .ok_or_else(||BrepError::InvalidInput("spray finish needs a live timber member".into()))?;
            let Some((StockMaterial::Timber,[lo,hi]))=member.certified_stock else{
                return Err(BrepError::InvalidInput("spray finish needs certified timber".into()));
            };
            let tolerance=(8.0*f32::EPSILON as f64*hi[2].abs().max(1.0)).min((hi[2]-lo[2])*0.001);
            if !pointer.into_iter().all(f64::is_finite)||(pointer[2]-hi[2]).abs()>tolerance
                ||(0..2).any(|axis|pointer[axis]<lo[axis]||pointer[axis]>hi[axis]){
                return Err(BrepError::InvalidInput("select the timber top with its mounting fixture".into()));
            }
            let ProcessMeasure::FinishingBoothSprayFan{datum,..}=&mut measure else{
                return Err(BrepError::InvalidInput("expected finishing booth spray fan".into()));
            };
            *datum=[pointer[0],pointer[1],hi[2]];
            let occupied=tree.leaves().filter(|p|p.id!=input).map(|p|p.bounds);
            let plan=certified_finishing_spray(member.certified_stock,&measure,occupied,&member.spray_coats)
                .map_err(|reason|BrepError::InvalidInput(reason.into()))?;
            Ok((measure,plan))
        });
        preview.replay.retire_unreferenced();
        result
    })
}
`;
    if(split){
        body=body.replace("replay_tree(&mut preview.replay,scene,Some(cursor))","preview.replay_at(scene,Some(cursor))")
            .replace("preview.replay.retire_unreferenced()","preview.retire_unreferenced()")
            .replaceAll("member.certified_stock","member.certified_stock()").replace("map(|p|p.bounds)","map(|p|p.bounds())");
        const importAnchor=s.split("\n").find(x=>x.startsWith("use semio_s_artifact_process_process3d_machine_planning::recipe_adapters::"));
        s=once(s,importAnchor,"use semio_s_artifact_process_process3d_machine_planning::finishing_spray_boundary::certified_finishing_spray;\n"+importAnchor);
    }
    return once(s,placement,body+placement);
}
if(split)await edit(placementPath,installPlacement);
if(split){
    const core=edits.find(([p])=>p.endsWith("/🌳tree/🧮️evaluation/🦀️.rs"));
    assert(core);
    const prefixPath=[...prefix.keys()].find(p=>p.includes("replay-core")&&p.endsWith("/🦀️.rs"));
    assert(prefixPath);
    await edit(prefixPath,source=>{
        const rustUse=source.split("\n").find(l=>l.startsWith("pub use semio_s_artifact_process_process3d_machine_planning::{"));
        return once(source,rustUse,once(rustUse,"curing_compound,","curing_compound,finishing_spray,"));
    });
}
for(const [path,,value] of edits){
    assert(Buffer.byteLength(resolve(path))<=256,path);
    const fmt=Bun.spawnSync([process.env.SEMIO_PLACEMENT_RUSTFMT??Bun.which("rustfmt"),"--edition","2024","--config","skip_children=true","--emit","stdout"],{
        stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe",
    });
    assert.equal(fmt.exitCode,0,path+" "+fmt.stderr.toString());
}
export const plannedEdits=edits;
console.log("Spray finish clearance and retained solid replay staged across "+edits.length+" guarded paths.");
