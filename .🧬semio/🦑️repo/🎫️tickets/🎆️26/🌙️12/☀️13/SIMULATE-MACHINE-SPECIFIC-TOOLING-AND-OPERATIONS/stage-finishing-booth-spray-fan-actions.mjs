import assert from "node:assert/strict";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const prefix=globalThis.finishingSprayEditorPrefix??new Map();
const plannedEdits=[];
const source=async part=>prefix.get(root+part)??await Bun.file(root+part).text();
function inject(s,key,insert) {
    const line=s.split("\n").find(x=>x.includes(key));
    assert(line,key);
    assert.equal(s.split(line).length,2,line);
    return s.replace(line,()=>line+"\n"+insert);
}
async function edit(part,fn) {
    const before=await source(part),after=fn(before);
    assert.notEqual(after,before);
    plannedEdits.push([root+part,before,after]);
}
const editor="🦀️.rs", manifest="📜️manifest/🦀️.rs";
const formOwner=(await source(editor)).includes('.action_args("armScrewGunDrive"')?editor:manifest;
const contractOwner=(await source(editor)).includes('"armScrewGunDrive" => ToolExecutionContract')?editor:manifest;
const base='ActionArgDef::text("machineId",LocalizedLabel::native("Machine","Maschine")).required(),ActionArgDef::text("capabilityId",LocalizedLabel::native("Capability","Fähigkeit")).required()';
const position='ActionArgDef::vector("position",LocalizedLabel::native("Spray Area Center (m)","Mitte der Sprühfläche (m)"),3).required()';
const support=[
    'ActionArgDef::vector("supportMin",LocalizedLabel::native("Support Minimum (m)","Auflage Minimum (m)"),3).required()',
    'ActionArgDef::vector("supportMax",LocalizedLabel::native("Support Maximum (m)","Auflage Maximum (m)"),3).required()',
    'ActionArgDef::vector("boothMin",LocalizedLabel::native("Booth Minimum (m)","Kabine Minimum (m)"),3).required()',
    'ActionArgDef::vector("boothMax",LocalizedLabel::native("Booth Maximum (m)","Kabine Maximum (m)"),3).required()',
    'ActionArgDef::number("secondsSincePriorCoat",LocalizedLabel::native("Time Since Prior Coat (s)","Zeit seit der letzten Schicht (s)")).required()',
    'ActionArgDef::toggle("ventilated",LocalizedLabel::native("Booth Is Ventilated","Kabine ist belüftet")).required()',
    'ActionArgDef::toggle("maskConfirmed",LocalizedLabel::native("Masking Is In Place","Abdeckung ist angebracht")).required()',
    'ActionArgDef::toggle("surfaceClean",LocalizedLabel::native("Surface Is Clean","Oberfläche ist sauber")).required()',
].join(",");
const contracts=s=>inject(s,'"armScrewGunDrive" => ToolExecutionContract',`            "addFinishingBoothSprayFan" => ToolExecutionContract::bounded_first_step(8_192,64,1,16_384,7_500),
            "armFinishingBoothSprayFan" => ToolExecutionContract::bounded_first_step(8_192,64,1,16_384,7_500),`);
function forms(s) {
    s=inject(s,'.action_with(ActionDefinition::new("armScrewGunDrive"',`            .mutation_command("addFinishingBoothSprayFan",LocalizedLabel::native("Spray Timber Surface","Holzoberfläche sprühen"),"document")
            .action_with(ActionDefinition::new("armFinishingBoothSprayFan",LocalizedLabel::native("Set Spray Booth and Mask","Sprühkabine und Maske festlegen"),ActionKind::View,"placement"))`);
    return inject(s,'.action_args("armScrewGunDrive"',`            .command_args("addFinishingBoothSprayFan",vec![${base},${position},${support}])
            .action_args("armFinishingBoothSprayFan",vec![${base},${support}])`);
}
if(formOwner===contractOwner) await edit(formOwner,s=>forms(contracts(s)));
else {
    await edit(contractOwner,contracts);
    await edit(formOwner,forms);
}
const fmt=process.env.SEMIO_PLACEMENT_RUSTFMT??Bun.which("rustfmt");
assert(fmt);
for(const [path,,after] of plannedEdits) {
    const result=Bun.spawnSync([fmt,"--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});
    assert.equal(result.exitCode,0,path+" "+result.stderr.toString());
}
export {plannedEdits};
