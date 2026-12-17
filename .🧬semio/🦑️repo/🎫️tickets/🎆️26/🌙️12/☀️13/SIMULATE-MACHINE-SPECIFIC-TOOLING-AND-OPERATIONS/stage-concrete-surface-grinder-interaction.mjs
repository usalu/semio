import assert from "node:assert/strict";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const prefix=globalThis.surfaceGrindPrefix??new Map();
const plannedEdits=[];
const once=(text,old,next)=>{assert(old);assert.equal(text.split(old).length,2,old);return text.replace(old,()=>next);};
async function edit(part,fn) {
    const path=root+part,before=prefix.get(path)??await Bun.file(path).text(),after=fn(before);
    assert.notEqual(after,before);
    plannedEdits.push([path,before,after]);
}
const rustPath="🫧️transient/👆️placement/🦀️.rs";
await edit(rustPath,s=>{
    const type="semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure";
    const field="    cnc_fixture: Option<"+type+">,";
    s=once(s,field,`    surface_grind_fixture: Option<${type}>,
    surface_grind_member: Option<String>,
    surface_grind_signature: Option<String>,
`+field);
    const retirement="cnc_fixture, cnc_member, cnc_signature,";
    s=once(s,retirement,"surface_grind_fixture, surface_grind_member, surface_grind_signature, "+retirement);
    const template=s.split("\n").find(x=>x.startsWith("    pub(super) fn cnc_fixture_for("));
    let own=template.replaceAll("cnc_fixture","surface_grind_fixture").replaceAll("cnc_member","surface_grind_member").replaceAll("cnc_signature","surface_grind_signature");
    own=once(own,"let (machine,capability)=self.capability()?;let (_,capability)=semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability)?;","let (machine,capability_id)=self.capability()?;let (_,capability)=semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability_id)?;");
    own=once(own,'format!("{signature}:{cursor}:{settings:?}:{fixture:?}")','format!("{signature}:{cursor}:{machine}:{capability_id}:{settings:?}:{fixture:?}")');
    s=once(s,template,own+"\n"+template);
    const armTag=" | Process3dCommand::ArmCncRouterSlotRoute(_)";
    assert(s.split(armTag).length>=3);
    s=s.replaceAll(armTag,armTag+" | Process3dCommand::ArmConcreteSurfaceGrind(_)");
    const start=s.indexOf("            Process3dCommand::ArmCncRouterSlotRoute(target) => {");
    const end=s.indexOf("            }\n",start);
    assert(start>=0&&end>start);
    const old=s.slice(start,end+"            }\n".length);
    const guard="if !target.vacuum_confirmed||!(0..3).all(|i|target.bed_min[i].is_finite()&&target.bed_max[i].is_finite()&&target.bed_min[i]<target.bed_max[i])||![target.cup_one,target.cup_two,target.cup_three].iter().flatten().all(|n|n.is_finite())";
    let block=once(old,guard,"if !target.valid_witness()")
        .replaceAll("CncRouterSlotRoute","ConcreteSurfaceGrind").replaceAll("cnc_fixture","surface_grind_fixture")
        .replaceAll("cnc_member","surface_grind_member").replaceAll("cnc_signature","surface_grind_signature");
    block=once(block,'format!("{signature}:{cursor}:{settings:?}:{fixture:?}")','format!("{signature}:{cursor}:{}:{}:{settings:?}:{fixture:?}",target.machine_id,target.capability_id)');
    block=once(block,"bed_min,bed_max,cup_one,cup_two,cup_three,vacuum_confirmed,..","platform_min,platform_max,supported,extraction_confirmed,start,end,.. ");
    block=once(block,"(*bed_min,*bed_max,*cup_one,*cup_two,*cup_three,*vacuum_confirmed)=(target.bed_min,target.bed_max,target.cup_one,target.cup_two,target.cup_three,true);",
        "(*platform_min,*platform_max,*supported,*extraction_confirmed)=(target.platform_min,target.platform_max,target.supported,target.extraction_confirmed);*start=[0.0;3];*end=[target.feed_length,0.0,0.0];");
    return once(s,old,block+old);
});
await edit("🫧️transient/👆️placement/🧬️schema/🔣️.json",s=>{
    const doc=JSON.parse(s),fields=doc.$defs.PlacementFixtures.properties;
    assert(!fields.surfaceGrindFixture&&!fields.surfaceGrindMember&&!fields.surfaceGrindSignature);
    fields.surfaceGrindFixture=structuredClone(fields.cncFixture);
    const discriminant=fields.surfaceGrindFixture.anyOf[1].allOf[1].properties.measure;
    assert.equal(discriminant.const,"cncRouterSlotRoute");
    discriminant.const="concreteSurfaceGrind";
    fields.surfaceGrindMember=structuredClone(fields.cncMember);
    fields.surfaceGrindSignature=structuredClone(fields.cncSignature);
    return JSON.stringify(doc,null,2)+"\n";
});
await edit("🧵️retained-commands/🦀️.rs",s=>{
    const tool='    "addCncRouterSlotRoute",';
    s=once(s,tool,'    "addConcreteSurfaceGrind",\n    "armConcreteSurfaceGrind",\n'+tool);
    const lane=s.split("\n").find(x=>x.includes('tool_id: "armCncRouterSlotRoute"'));
    s=once(s,lane,lane+`\n        semio_plugin::ArtifactToolPublicationContract { tool_id: "armConcreteSurfaceGrind", lanes: &[semio_plugin::ArtifactToolPublicationLane::EphemeralWrite] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "addConcreteSurfaceGrind", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact,semio_plugin::ArtifactToolPublicationLane::Config] },`);
    const old=s.split("\n").find(x=>x.includes("MeasureRecipe::CncRouterSlotRoute")&&x.includes("cnc_fixture_for"));
    let block=old.replaceAll("CncRouterSlotRoute","ConcreteSurfaceGrind")
        .replaceAll("cnc_router_slot_route","concrete_surface_grind").replaceAll("cnc_fixture_for","surface_grind_fixture_for");
    block=once(block,"bed_min,bed_max,cup_one,cup_two,cup_three,vacuum_confirmed,..","platform_min,platform_max,supported,extraction_confirmed,start,end,..");
    block=once(block,"bed_min:*bed_min,bed_max:*bed_max,cup_one:*cup_one,cup_two:*cup_two,cup_three:*cup_three,vacuum_confirmed:*vacuum_confirmed",
        "platform_min:*platform_min,platform_max:*platform_max,supported:*supported,extraction_confirmed:*extraction_confirmed,feed_length:end[0]-start[0]");
    return once(s,old,block+"\n"+old);
});
await edit("🪟️editor-impl/🦀️.rs",s=>{
    const work=s.split("\n").find(x=>x.includes('if matches!(tool_id, "worldPointerMove"')&&x.includes('"armCncRouterSlotRoute"'));
    s=once(s,work,work.replace('"armCncRouterSlotRoute"','"armCncRouterSlotRoute" | "armConcreteSurfaceGrind"'));
    const line=s.split("\n").find(x=>x.includes("workpiece::render_with_route_placement(")&&x.includes("view_state.locale"));
    return once(s,line,line.replace("view_state.locale","hover.surface_grind_fixture_for(selected_ids,doc,config.resolved_up_to), view_state.locale"));
});
const fmt=process.env.SEMIO_PLACEMENT_RUSTFMT??Bun.which("rustfmt");
assert(fmt);
for(const [path,,after] of plannedEdits.filter(([path])=>path.endsWith(".rs"))) {
    const result=Bun.spawnSync([fmt,"--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});
    assert.equal(result.exitCode,0,path+" "+result.stderr.toString());
}
export {plannedEdits};
