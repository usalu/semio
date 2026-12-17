import assert from "node:assert/strict";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const prefix=globalThis.finishingSprayEditorPrefix??new Map();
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
    s=once(s,field,`    finishing_spray_fixture: Option<${type}>,
    finishing_spray_member: Option<String>,
    finishing_spray_signature: Option<String>,
`+field);
    const retirement="cnc_fixture, cnc_member, cnc_signature,";
    s=once(s,retirement,"finishing_spray_fixture, finishing_spray_member, finishing_spray_signature, "+retirement);
    const template=s.split("\n").find(x=>x.startsWith("    pub(super) fn cnc_fixture_for("));
    let own=template.replaceAll("cnc_fixture","finishing_spray_fixture").replaceAll("cnc_member","finishing_spray_member").replaceAll("cnc_signature","finishing_spray_signature");
    own=once(own,"let (machine,capability)=self.capability()?;let (_,capability)=semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability)?;","let (machine,capability_id)=self.capability()?;let (_,capability)=semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability_id)?;");
    own=once(own,'format!("{signature}:{cursor}:{settings:?}:{fixture:?}")','format!("{signature}:{cursor}:{machine}:{capability_id}:{settings:?}:{fixture:?}")');
    s=once(s,template,own+"\n"+template);
    const armTag=" | Process3dCommand::ArmCncRouterSlotRoute(_)";
    assert(s.split(armTag).length>=3);
    s=s.replaceAll(armTag,armTag+" | Process3dCommand::ArmFinishingBoothSprayFan(_)");
    const start=s.indexOf("            Process3dCommand::ArmCncRouterSlotRoute(target) => {");
    const end=s.indexOf("            }\n",start);
    assert(start>=0&&end>start);
    const old=s.slice(start,end+"            }\n".length);
    const guard="if !target.vacuum_confirmed||!(0..3).all(|i|target.bed_min[i].is_finite()&&target.bed_max[i].is_finite()&&target.bed_min[i]<target.bed_max[i])||![target.cup_one,target.cup_two,target.cup_three].iter().flatten().all(|n|n.is_finite())";
    let block=once(old,guard,"if !target.valid_witness()")
        .replaceAll("CncRouterSlotRoute","FinishingBoothSprayFan").replaceAll("cnc_fixture","finishing_spray_fixture")
        .replaceAll("cnc_member","finishing_spray_member").replaceAll("cnc_signature","finishing_spray_signature");
    block=once(block,'format!("{signature}:{cursor}:{settings:?}:{fixture:?}")','format!("{signature}:{cursor}:{}:{}:{settings:?}:{fixture:?}",target.machine_id,target.capability_id)');
    block=once(block,"bed_min,bed_max,cup_one,cup_two,cup_three,vacuum_confirmed,..","support_min,support_max,booth_min,booth_max,seconds_since_prior_coat,ventilated,mask_confirmed,surface_clean,..");
    block=once(block,"(*bed_min,*bed_max,*cup_one,*cup_two,*cup_three,*vacuum_confirmed)=(target.bed_min,target.bed_max,target.cup_one,target.cup_two,target.cup_three,true);",
        "(*support_min,*support_max,*booth_min,*booth_max,*seconds_since_prior_coat,*ventilated,*mask_confirmed,*surface_clean)=(target.support_min,target.support_max,target.booth_min,target.booth_max,target.seconds_since_prior_coat,target.ventilated,target.mask_confirmed,target.surface_clean);");
    return once(s,old,block+old);
});
await edit("🫧️transient/👆️placement/🧬️schema/🔣️.json",s=>{
    const doc=JSON.parse(s),fields=doc.$defs.PlacementFixtures.properties;
    assert(!fields.finishingSprayFixture&&!fields.finishingSprayMember&&!fields.finishingSpraySignature);
    fields.finishingSprayFixture=structuredClone(fields.cncFixture);
    const discriminant=fields.finishingSprayFixture.anyOf[1].allOf[1].properties.measure;
    assert.equal(discriminant.const,"cncRouterSlotRoute");
    discriminant.const="finishingBoothSprayFan";
    fields.finishingSprayMember=structuredClone(fields.cncMember);
    fields.finishingSpraySignature=structuredClone(fields.cncSignature);
    return JSON.stringify(doc,null,2)+"\n";
});
await edit("🧵️retained-commands/🦀️.rs",s=>{
    const tool='    "addCncRouterSlotRoute",';
    s=once(s,tool,'    "addFinishingBoothSprayFan",\n    "armFinishingBoothSprayFan",\n'+tool);
    const lane=s.split("\n").find(x=>x.includes('tool_id: "armCncRouterSlotRoute"'));
    s=once(s,lane,lane+`\n        semio_plugin::ArtifactToolPublicationContract { tool_id: "armFinishingBoothSprayFan", lanes: &[semio_plugin::ArtifactToolPublicationLane::EphemeralWrite] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "addFinishingBoothSprayFan", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact,semio_plugin::ArtifactToolPublicationLane::Config] },`);
    const old=s.split("\n").find(x=>x.includes("MeasureRecipe::CncRouterSlotRoute")&&x.includes("cnc_fixture_for"));
    let block=old.replaceAll("CncRouterSlotRoute","FinishingBoothSprayFan")
        .replaceAll("cnc_router_slot_route","finishing_booth_spray_fan").replaceAll("cnc_fixture_for","finishing_spray_fixture_for");
    block=once(block,"bed_min,bed_max,cup_one,cup_two,cup_three,vacuum_confirmed,..","support_min,support_max,booth_min,booth_max,seconds_since_prior_coat,ventilated,mask_confirmed,surface_clean,..");
    block=once(block,"bed_min:*bed_min,bed_max:*bed_max,cup_one:*cup_one,cup_two:*cup_two,cup_three:*cup_three,vacuum_confirmed:*vacuum_confirmed",
        "support_min:*support_min,support_max:*support_max,booth_min:*booth_min,booth_max:*booth_max,seconds_since_prior_coat:*seconds_since_prior_coat,ventilated:*ventilated,mask_confirmed:*mask_confirmed,surface_clean:*surface_clean");
    return once(s,old,block+"\n"+old);
});
await edit("🪟️editor-impl/🦀️.rs",s=>{
    const work=s.split("\n").find(x=>x.includes('if matches!(tool_id, "worldPointerMove"')&&x.includes('"armCncRouterSlotRoute"'));
    s=once(s,work,work.replace('"armCncRouterSlotRoute"','"armCncRouterSlotRoute" | "armFinishingBoothSprayFan"'));
    const line=s.split("\n").find(x=>x.includes("workpiece::render_with_route_placement(")&&x.includes("view_state.locale"));
    return once(s,line,line.replace("view_state.locale","hover.finishing_spray_fixture_for(selected_ids,doc,config.resolved_up_to), view_state.locale"));
});
const fmt=process.env.SEMIO_PLACEMENT_RUSTFMT??Bun.which("rustfmt");
assert(fmt);
for(const [path,,after] of plannedEdits.filter(([path])=>path.endsWith(".rs"))) {
    const result=Bun.spawnSync([fmt,"--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});
    assert.equal(result.exitCode,0,path+" "+result.stderr.toString());
}
export {plannedEdits};
