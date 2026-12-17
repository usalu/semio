import assert from "node:assert/strict";
import {resolve} from "node:path";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const prefix=globalThis.surfaceGrindPrefix??new Map();
const plannedEdits=[];
const once=(text,old,next)=>{assert(old);assert.equal(text.split(old).length,2,old);return text.replace(old,()=>next);};
const own="🎭️modes/✏️edit/🪟️windows/🪚️workpiece/";
const ghostPath=root+own+"👆️placement/🪨️.rs";
async function edit(part,fn) {
    const path=root+part,before=prefix.get(path)??await Bun.file(path).text(),after=fn(before);
    assert.notEqual(after,before);
    plannedEdits.push([path,before,after]);
}
assert(!prefix.has(ghostPath)&&!(await Bun.file(ghostPath).exists()));
const ghost=await Bun.file(import.meta.dir+"/concrete-surface-grinder-preview.rs").text();
plannedEdits.push([ghostPath,null,ghost]);
await edit(own+"👆️placement/🦀️.rs",s=>{
    const mod="/// 🛞️ Displays the blade and conservative wheeled, guarded motor sweeps.";
    s=once(s,mod,'#[path = "🪨️.rs"]\nmod surface_grind_preview;\npub use surface_grind_preview::surface_grind_ghost_json;\n'+mod);
    for(const [lead,older,grind] of [
        ["    let stock = if matches!(measure,","ProcessMeasure::CncRouterSlotRoute { .. }","ProcessMeasure::ConcreteSurfaceGrind { .. }"],
        ["    if matches!(capability.recipe, MeasureRecipe::SpotWeld","MeasureRecipe::CncRouterSlotRoute { .. }","MeasureRecipe::ConcreteSurfaceGrind { .. }"],
        ["    if matches!(&assessment.measure, ProcessMeasure::SpotWeld","ProcessMeasure::BlindRivet { .. }","ProcessMeasure::ConcreteSurfaceGrind { .. }"],
        ["        ProcessMeasure::RoutedPass { .. } | ProcessMeasure::ShearSheet","ProcessMeasure::CncRouterSlotRoute { .. }","ProcessMeasure::ConcreteSurfaceGrind { .. }"],
    ]){const line=s.split("\n").find(x=>x.startsWith(lead));s=once(s,line,once(line,older,older+" | "+grind));}
    const anchor="        ProcessMeasure::WetCure { duration_seconds, blanket_width, blanket_depth, .. } => Some([*duration_seconds, *blanket_width, *blanket_depth]),";
    return once(s,anchor,`        ProcessMeasure::ConcreteSurfaceGrind {pad_diameter,grind_depth,feed_travel,..} =>
            ([*pad_diameter,*grind_depth,*feed_travel].into_iter().all(|v|v.is_finite()&&v>0.0)).then_some([*pad_diameter,*feed_travel,*grind_depth]),
`+anchor);
});
await edit(own+"🦀️.rs",s=>{
    let line=s.split("\n").find(x=>x.includes("granularity, position, chosen,")&&x.includes(", locale)"));
    s=once(s,line,once(line,", locale)",", None, locale)"));
    line=s.split("\n").find(x=>x.startsWith("pub fn render_with_route_placement("));
    s=once(s,line,once(line,", locale: semio_plugin::Locale)",", surface_grind_fixture: Option<&semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure>, locale: semio_plugin::Locale)"));
    line=s.split("\n").find(x=>x.includes("let cnc_ghost=assessment.as_mut()"));
    const block=line.replaceAll("cnc_ghost","surface_grind_ghost").replaceAll("CncRouterSlotRoute","ConcreteSurfaceGrind")
        .replaceAll("cnc_fixture","surface_grind_fixture").replaceAll("cnc_router_slot_placement_at","surface_grind_placement_at")
        .replaceAll("cnc_router_slot_rule_context","surface_grind_rule_context").replaceAll("cnc_router_slot_ghost_json","surface_grind_ghost_json");
    s=once(s,line,block+"\n"+line);
    s=once(s,".or(cnc_ghost)",".or(surface_grind_ghost).or(cnc_ghost)");
    const message="    let Some(mut message) = active_tool else { return Ok(surface); };";
    return once(s,message,message+`\n    if active_capability.is_some_and(|(_,capability)|matches!(capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::ConcreteSurfaceGrind { .. })) {message.push_str(if labels.is_de(){" · Abstützung und Staubabsaugung bestätigen"}else{" · Confirm slab support and dust extraction"});}`);
});
await edit("🎮️commands/🔎️inspector/🦀️.rs",s=>{
    const a=" | ProcessMeasure::CncRouterSlotRoute { .. }";
    assert(s.split(a).length>=4);
    return s.replaceAll(a,a+" | ProcessMeasure::ConcreteSurfaceGrind { .. }");
});
await edit("🎮️commands/🌍️world/🦀️.rs",s=>{
    const a="            if matches!(step.measure,ProcessMeasure::CncRouterSlotRoute { .. }) {return None;}";
    return once(s,a,a+"\n"+a.replace("CncRouterSlotRoute","ConcreteSurfaceGrind"));
});
const fmt=process.env.SEMIO_PLACEMENT_RUSTFMT??Bun.which("rustfmt");
assert(fmt);
for(const [path,,after] of plannedEdits) {
    assert(Buffer.byteLength(resolve(path))<=256,path);
    const result=Bun.spawnSync([fmt,"--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});
    assert.equal(result.exitCode,0,path+" "+result.stderr.toString());
}
export {plannedEdits};
