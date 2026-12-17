import assert from "node:assert/strict";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const prefix=globalThis.deburringEdgeEditorPrefix??new Map();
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
    s=once(s,field,`    edge_chamfer_fixture: Option<${type}>,
    edge_chamfer_member: Option<String>,
    edge_chamfer_signature: Option<String>,
`+field);
    const retirement="cnc_fixture, cnc_member, cnc_signature,";
    s=once(s,retirement,"edge_chamfer_fixture, edge_chamfer_member, edge_chamfer_signature, "+retirement);
    const template=s.split("\n").find(x=>x.startsWith("    pub(super) fn cnc_fixture_for("));
    let own=template.replaceAll("cnc_fixture","edge_chamfer_fixture").replaceAll("cnc_member","edge_chamfer_member").replaceAll("cnc_signature","edge_chamfer_signature");
    own=once(own,"let (machine,capability)=self.capability()?;let (_,capability)=semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability)?;","let (machine,capability_id)=self.capability()?;let (_,capability)=semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability_id)?;");
    own=once(own,'format!("{signature}:{cursor}:{settings:?}:{fixture:?}")','format!("{signature}:{cursor}:{machine}:{capability_id}:{settings:?}:{fixture:?}")');
    s=once(s,template,own+"\n"+template);
    const armTag=" | Process3dCommand::ArmCncRouterSlotRoute(_)";
    assert(s.split(armTag).length>=3);
    s=s.replaceAll(armTag,armTag+" | Process3dCommand::ArmDeburringMachineEdgeChamfer(_)");
    const start=s.indexOf("            Process3dCommand::ArmCncRouterSlotRoute(target) => {");
    const end=s.indexOf("            }\n",start);
    assert(start>=0&&end>start);
    const old=s.slice(start,end+"            }\n".length);
    const guard="if !target.vacuum_confirmed||!(0..3).all(|i|target.bed_min[i].is_finite()&&target.bed_max[i].is_finite()&&target.bed_min[i]<target.bed_max[i])||![target.cup_one,target.cup_two,target.cup_three].iter().flatten().all(|n|n.is_finite())";
    let block=once(old,guard,"if !target.valid_witness()")
        .replaceAll("CncRouterSlotRoute","DeburringMachineEdgeChamfer").replaceAll("cnc_fixture","edge_chamfer_fixture")
        .replaceAll("cnc_member","edge_chamfer_member").replaceAll("cnc_signature","edge_chamfer_signature");
    block=once(block,'format!("{signature}:{cursor}:{settings:?}:{fixture:?}")','format!("{signature}:{cursor}:{}:{}:{settings:?}:{fixture:?}",target.machine_id,target.capability_id)');
    block=once(block,"bed_min,bed_max,cup_one,cup_two,cup_three,vacuum_confirmed,..","support_min,support_max,travel_min,travel_max,locked,guarded,extraction_confirmed,.. ");
    block=once(block,"(*bed_min,*bed_max,*cup_one,*cup_two,*cup_three,*vacuum_confirmed)=(target.bed_min,target.bed_max,target.cup_one,target.cup_two,target.cup_three,true);",
        "(*support_min,*support_max,*travel_min,*travel_max,*locked,*guarded,*extraction_confirmed)=(target.support_min,target.support_max,target.travel_min,target.travel_max,target.locked,target.guarded,target.extraction_confirmed);");
    return once(s,old,block+old);
});
await edit("🫧️transient/👆️placement/🧬️schema/🔣️.json",s=>{
    const doc=JSON.parse(s),fields=doc.$defs.PlacementFixtures.properties;
    assert(!fields.edgeChamferFixture&&!fields.edgeChamferMember&&!fields.edgeChamferSignature);
    fields.edgeChamferFixture=structuredClone(fields.cncFixture);
    const discriminant=fields.edgeChamferFixture.anyOf[1].allOf[1].properties.measure;
    assert.equal(discriminant.const,"cncRouterSlotRoute");
    discriminant.const="deburringMachineEdgeChamfer";
    fields.edgeChamferMember=structuredClone(fields.cncMember);
    fields.edgeChamferSignature=structuredClone(fields.cncSignature);
    return JSON.stringify(doc,null,2)+"\n";
});
await edit("🧵️retained-commands/🦀️.rs",s=>{
    const tool='    "addCncRouterSlotRoute",';
    s=once(s,tool,'    "addDeburringMachineEdgeChamfer",\n    "armDeburringMachineEdgeChamfer",\n'+tool);
    const lane=s.split("\n").find(x=>x.includes('tool_id: "armCncRouterSlotRoute"'));
    s=once(s,lane,lane+`\n        semio_plugin::ArtifactToolPublicationContract { tool_id: "armDeburringMachineEdgeChamfer", lanes: &[semio_plugin::ArtifactToolPublicationLane::EphemeralWrite] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "addDeburringMachineEdgeChamfer", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact,semio_plugin::ArtifactToolPublicationLane::Config] },`);
    const old=s.split("\n").find(x=>x.includes("MeasureRecipe::CncRouterSlotRoute")&&x.includes("cnc_fixture_for"));
    let block=old.replaceAll("CncRouterSlotRoute","DeburringMachineEdgeChamfer")
        .replaceAll("cnc_router_slot_route","deburring_machine_edge_chamfer").replaceAll("cnc_fixture_for","edge_chamfer_fixture_for");
    block=once(block,"bed_min,bed_max,cup_one,cup_two,cup_three,vacuum_confirmed,..","support_min,support_max,travel_min,travel_max,locked,guarded,extraction_confirmed,..");
    block=once(block,"bed_min:*bed_min,bed_max:*bed_max,cup_one:*cup_one,cup_two:*cup_two,cup_three:*cup_three,vacuum_confirmed:*vacuum_confirmed",
        "support_min:*support_min,support_max:*support_max,travel_min:*travel_min,travel_max:*travel_max,locked:*locked,guarded:*guarded,extraction_confirmed:*extraction_confirmed");
    return once(s,old,block+"\n"+old);
});
await edit("🪟️editor-impl/🦀️.rs",s=>{
    const work=s.split("\n").find(x=>x.includes('if matches!(tool_id, "worldPointerMove"')&&x.includes('"armCncRouterSlotRoute"'));
    s=once(s,work,work.replace('"armCncRouterSlotRoute"','"armCncRouterSlotRoute" | "armDeburringMachineEdgeChamfer"'));
    const line=s.split("\n").find(x=>x.includes("workpiece::render_with_route_placement(")&&x.includes("view_state.locale"));
    return once(s,line,line.replace("view_state.locale","hover.edge_chamfer_fixture_for(selected_ids,doc,config.resolved_up_to), view_state.locale"));
});
const fmt=process.env.SEMIO_PLACEMENT_RUSTFMT??Bun.which("rustfmt");
assert(fmt);
for(const [path,,after] of plannedEdits.filter(([path])=>path.endsWith(".rs"))) {
    const result=Bun.spawnSync([fmt,"--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});
    assert.equal(result.exitCode,0,path+" "+result.stderr.toString());
}
export {plannedEdits};
