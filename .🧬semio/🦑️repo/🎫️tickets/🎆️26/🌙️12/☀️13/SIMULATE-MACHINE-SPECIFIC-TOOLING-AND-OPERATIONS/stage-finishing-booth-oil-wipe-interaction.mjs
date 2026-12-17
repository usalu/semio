import assert from "node:assert/strict";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const prefix=globalThis.finishingOilPrefix??new Map();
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
    s=once(s,field,`    oil_fixture: Option<${type}>,
    oil_member: Option<String>,
    oil_signature: Option<String>,
`+field);
    const retirement="cnc_fixture, cnc_member, cnc_signature,";
    s=once(s,retirement,"oil_fixture, oil_member, oil_signature, "+retirement);
    const template=s.split("\n").find(x=>x.startsWith("    pub(super) fn cnc_fixture_for("));
    let own=template.replaceAll("cnc_fixture","oil_fixture").replaceAll("cnc_member","oil_member").replaceAll("cnc_signature","oil_signature");
    own=once(own,"let (machine,capability)=self.capability()?;let (_,capability)=semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability)?;","let (machine,capability_id)=self.capability()?;let (_,capability)=semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability_id)?;");
    own=once(own,'format!("{signature}:{cursor}:{settings:?}:{fixture:?}")','format!("{signature}:{cursor}:{machine}:{capability_id}:{settings:?}:{fixture:?}")');
    s=once(s,template,own+"\n"+template);
    const armTag=" | Process3dCommand::ArmCncRouterSlotRoute(_)";
    assert(s.split(armTag).length>=3);
    s=s.replaceAll(armTag,armTag+" | Process3dCommand::ArmFinishingBoothOilWipe(_)");
    const start=s.indexOf("            Process3dCommand::ArmCncRouterSlotRoute(target) => {");
    const end=s.indexOf("            }\n",start);
    assert(start>=0&&end>start);
    const old=s.slice(start,end+"            }\n".length);
    const guard="if !target.vacuum_confirmed||!(0..3).all(|i|target.bed_min[i].is_finite()&&target.bed_max[i].is_finite()&&target.bed_min[i]<target.bed_max[i])||![target.cup_one,target.cup_two,target.cup_three].iter().flatten().all(|n|n.is_finite())";
    let block=once(old,guard,"if !target.valid_witness()")
        .replaceAll("CncRouterSlotRoute","FinishingBoothOilWipe").replaceAll("cnc_fixture","oil_fixture")
        .replaceAll("cnc_member","oil_member").replaceAll("cnc_signature","oil_signature");
    block=once(block,'format!("{signature}:{cursor}:{settings:?}:{fixture:?}")','format!("{signature}:{cursor}:{}:{}:{settings:?}:{fixture:?}",target.machine_id,target.capability_id)');
    block=once(block,"bed_min,bed_max,cup_one,cup_two,cup_three,vacuum_confirmed,..","support_min,support_max,dry,dust_free,ventilation,..");
    block=once(block,"(*bed_min,*bed_max,*cup_one,*cup_two,*cup_three,*vacuum_confirmed)=(target.bed_min,target.bed_max,target.cup_one,target.cup_two,target.cup_three,true);",
        "(*support_min,*support_max,*dry,*dust_free,*ventilation)=(target.support_min,target.support_max,target.dry,target.dust_free,target.ventilation);");
    return once(s,old,block+old);
});
await edit("🫧️transient/👆️placement/🧬️schema/🔣️.json",s=>{
    const doc=JSON.parse(s),fields=doc.$defs.PlacementFixtures.properties;
    assert(!fields.oilFixture&&!fields.oilMember&&!fields.oilSignature);
    fields.oilFixture=structuredClone(fields.cncFixture);
    const discriminant=fields.oilFixture.anyOf[1].allOf[1].properties.measure;
    assert.equal(discriminant.const,"cncRouterSlotRoute");
    discriminant.const="finishingBoothOilWipe";
    fields.oilMember=structuredClone(fields.cncMember);
    fields.oilSignature=structuredClone(fields.cncSignature);
    return JSON.stringify(doc,null,2)+"\n";
});
await edit("🧵️retained-commands/🦀️.rs",s=>{
    const tool='    "addCncRouterSlotRoute",';
    s=once(s,tool,'    "addFinishingBoothOilWipe",\n    "armFinishingBoothOilWipe",\n'+tool);
    const lane=s.split("\n").find(x=>x.includes('tool_id: "armCncRouterSlotRoute"'));
    s=once(s,lane,lane+`\n        semio_plugin::ArtifactToolPublicationContract { tool_id: "armFinishingBoothOilWipe", lanes: &[semio_plugin::ArtifactToolPublicationLane::EphemeralWrite] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "addFinishingBoothOilWipe", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact,semio_plugin::ArtifactToolPublicationLane::Config] },`);
    const old=s.split("\n").find(x=>x.includes("MeasureRecipe::CncRouterSlotRoute")&&x.includes("cnc_fixture_for"));
    let block=old.replaceAll("CncRouterSlotRoute","FinishingBoothOilWipe")
        .replaceAll("cnc_router_slot_route","finishing_booth_oil_wipe").replaceAll("cnc_fixture_for","oil_fixture_for");
    block=once(block,"bed_min,bed_max,cup_one,cup_two,cup_three,vacuum_confirmed,..","support_min,support_max,dry,dust_free,ventilation,..");
    block=once(block,"bed_min:*bed_min,bed_max:*bed_max,cup_one:*cup_one,cup_two:*cup_two,cup_three:*cup_three,vacuum_confirmed:*vacuum_confirmed",
        "support_min:*support_min,support_max:*support_max,dry:*dry,dust_free:*dust_free,ventilation:*ventilation");
    return once(s,old,block+"\n"+old);
});
await edit("🪟️editor-impl/🦀️.rs",s=>{
    const work=s.split("\n").find(x=>x.includes('if matches!(tool_id, "worldPointerMove"')&&x.includes('"armCncRouterSlotRoute"'));
    s=once(s,work,work.replace('"armCncRouterSlotRoute"','"armCncRouterSlotRoute" | "armFinishingBoothOilWipe"'));
    const line=s.split("\n").find(x=>x.includes("workpiece::render_with_route_placement(")&&x.includes("view_state.locale"));
    return once(s,line,line.replace("view_state.locale","hover.oil_fixture_for(selected_ids,doc,config.resolved_up_to), view_state.locale"));
});
const fmt=process.env.SEMIO_PLACEMENT_RUSTFMT??Bun.which("rustfmt");
assert(fmt);
for(const [path,,after] of plannedEdits.filter(([path])=>path.endsWith(".rs"))) {
    const result=Bun.spawnSync([fmt,"--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});
    assert.equal(result.exitCode,0,path+" "+result.stderr.toString());
}
export {plannedEdits};
