import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🪚️workpiece/";
const edits=[],once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,"anchor: "+a);return s.replace(a,b)};
async function edit(part,fn){const path=root+part,before=await readFile(path,"utf8"),after=fn(before);assert.notEqual(before,after);edits.push([path,before,after]);}
await edit("👆️placement/🦀️.rs",t=>{
 const stock='ProcessMeasure::SpotWeld { .. } | ProcessMeasure::BlindRivet { .. } | ProcessMeasure::TwistDrill { .. } | ProcessMeasure::DadoCut { .. }';
 t=once(t,stock,stock+' | ProcessMeasure::PlungeGroove { .. }');
 const recipe='MeasureRecipe::SpotWeld { .. } | MeasureRecipe::BlindRivet { .. } | MeasureRecipe::TwistDrill { .. } | MeasureRecipe::DadoCut { .. }';
 t=once(t,recipe,recipe+' | MeasureRecipe::PlungeGroove { .. }');
 const dims='        ProcessMeasure::DadoCut { radius,width,exposure,.. } => Some([*radius,*width,*exposure]),';
 t=once(t,dims,dims+'\n        ProcessMeasure::PlungeGroove { radius,kerf,depth,min_web,travel,.. } => [*radius,*kerf,*depth,*min_web,*travel].into_iter().all(|v| v.is_finite() && v > 0.0).then_some([*radius,*kerf,*depth]).filter(|_| *depth < *radius),');
 const ghost=' | ProcessMeasure::DadoCut { .. } => return None,';
 t=once(t,ghost,' | ProcessMeasure::DadoCut { .. } | ProcessMeasure::PlungeGroove { .. } => return None,');
 const anchor='/// 🛤️ Shows the circular cutter at both ends of its motion and the resulting underside groove.';
 const add=`/// 🪚️ Shows both blade stations, the swept silhouette and its stopped surface opening.
pub fn plunge_groove_ghost_json(plan: &semio_s_artifact_process_process3d_inferences::plunge_groove::PlungePlan, tool: semio_s_artifact_process_process3d_inferences::plunge_groove::PlungeTool, state: &str) -> String {
    let [start,end]=plan.centers;
    let dx=end[0]-start[0]; let dy=end[1]-start[1]; let length=dx.hypot(dy);
    let tangent=[dx/length,dy/length]; let normal=[-tangent[1],tangent[0]];
    let wheel=|center:[f64;3],side:f64,phase:u32| {
        let angle=std::f64::consts::TAU*f64::from(phase)/24.0;
        [center[0]+tangent[0]*tool.radius*angle.cos()+normal[0]*side,
         center[1]+tangent[1]*tool.radius*angle.cos()+normal[1]*side,center[2]+tool.radius*angle.sin()]
    };
    let mut segments=Vec::new();
    for center in [start,end] {
        for side in [-tool.kerf/2.0,tool.kerf/2.0] {
            segments.extend((0..24).map(|i|(wheel(center,side,i),wheel(center,side,i+1))));
        }
        for i in (0..24).step_by(6) { segments.push((wheel(center,-tool.kerf/2.0,i),wheel(center,tool.kerf/2.0,i))); }
    }
    for side in [-tool.kerf/2.0,tool.kerf/2.0] {
        for phase in [6,18] { segments.push((wheel(start,side,phase),wheel(end,side,phase))); }
    }
    let top=start[2]-tool.radius+tool.depth;
    for i in 0..4 {
        let a=plan.footprint[i]; let b=plan.footprint[(i+1)%4];
        segments.push(([a[0],a[1],top],[b[0],b[1],top]));
    }
    let point=|p:[f64;3]| DslValue::Array(p.into_iter().map(DslValue::float).collect());
    let objects=segments.into_iter().map(|(from,to)|DslValue::object([
        ("kind".into(),DslValue::String("segment".into())),("role".into(),DslValue::String("plungeGroove".into())),
        ("state".into(),DslValue::String(state.into())),("from".into(),point(from)),("to".into(),point(to)),
    ])).collect();
    semio_framework_pack_json::to_json_string(&DslValue::Array(objects))
}

`;
 return once(t,anchor,add+anchor);
});
await edit("🦀️.rs",t=>{
 const flag='    let band_saw = active_capability.is_some_and(|(_, capability)| matches!(capability.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::BandSawCurve { .. }));';
 t=once(t,flag,flag+'\n    let plunge = active_capability.is_some_and(|(_, capability)| matches!(capability.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::PlungeGroove { .. }));');
 t=once(t,'position.filter(|_| !routed && !band_saw && profile.is_none())','position.filter(|_| !routed && !band_saw && !plunge && profile.is_none())');
 const anchor='    let band_plan = anchor.zip(curve_point).zip(position).and_then(|((start, mid), end)| {';
 const plan=`    let plunge_plan = anchor.zip(position).and_then(|(start,end)| {
        let (_, capability)=active_capability.filter(|_| plunge)?;
        let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
        let input=semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot,selected_ids);
        let producer=semio_s_artifact_process_process3d_model::snapshot::piece_producer(&input).and_then(|(id,_)|scene.steps.iter().position(|step|step.id==id)).map_or(0,|i|i+1);
        let cursor=config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
        let measure=semio_s_artifact_process_process3d_inferences::measure_for_capability(capability,Some(start));
        let (measure,tool,plan)=semio_s_artifact_process_process3d_inferences::plunge_placement_at(&scene,cursor,&input,measure,[start,end]).ok()?;
        let mut preview=semio_s_artifact_process_process3d_panels::preview::assess(capability,Some(&semio_s_artifact_process_process3d_inferences::plunge_rule_context(&plan)));
        preview.duration_seconds=capability.duration.setup_seconds+capability.duration.seconds_per_cubic_meter*plan.removed_volume;
        Some((measure,tool,plan,preview))
    });
    let plunge_ghost=plunge_plan.as_ref().map(|(_,tool,plan,preview)|placement::plunge_groove_ghost_json(plan,*tool,preview.state.slug()));
    let plunge_notice=plunge_plan.as_ref().and_then(|(_,_,_,preview)|semio_s_artifact_process_process3d_panels::preview::state_reason(preview.state,&preview.outcomes,labels));
`;
 t=once(t,anchor,plan+anchor);
 t=once(t,'let ghost = profile_ghost.or(band_ghost)','let ghost = plunge_ghost.or(profile_ghost).or(band_ghost)');
 const status='    let route_instruction = routed.then(|| match anchor.zip(position) {';
 t=once(t,status,`    let plunge_instruction = plunge.then(|| match (anchor,position,plunge_plan.is_some()) {
        (None,_,_) => labels.plunge_pick_start.as_str(),
        (Some(start),Some(end),false) if start!=end => labels.plunge_invalid.as_str(),
        _ => labels.plunge_pick_end.as_str(),
    });
`+status);
 return once(t,'profile_instruction.or(band_instruction).or(route_instruction)','plunge_notice.as_deref().or(plunge_instruction).or(profile_instruction).or(band_instruction).or(route_instruction)');
});
for(const [path,,after] of edits){
 const r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,path+" "+r.stderr.toString());
}
assert(!Bun.argv.includes("--apply"),"Dry-run only");
console.log("Plunge 3D blade ghost and workpiece view staged, anchored and syntax-parsed; no production writes.");

export const plannedEdits=edits;
