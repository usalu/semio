import assert from "node:assert/strict";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const prefix=globalThis.cncBallPrefix??new Map();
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
const position='ActionArgDef::vector("position",LocalizedLabel::native("Engraving Entry (m)","Gravureintritt (m)"),3).required()';
const support=[
    'ActionArgDef::vector("bedMin",LocalizedLabel::native("Vacuum Bed Minimum (m)","Vakuumtisch Minimum (m)"),3).required()',
    'ActionArgDef::vector("bedMax",LocalizedLabel::native("Vacuum Bed Maximum (m)","Vakuumtisch Maximum (m)"),3).required()',
    'ActionArgDef::vector("cupOne",LocalizedLabel::native("First Vacuum Cup (m)","Erster Vakuumsauger (m)"),2).required()',
    'ActionArgDef::vector("cupTwo",LocalizedLabel::native("Second Vacuum Cup (m)","Zweiter Vakuumsauger (m)"),2).required()',
    'ActionArgDef::vector("cupThree",LocalizedLabel::native("Third Vacuum Cup (m)","Dritter Vakuumsauger (m)"),2).required()',
    'ActionArgDef::toggle("vacuumConfirmed",LocalizedLabel::native("Vacuum Confirmed","Vakuum bestätigt")).required()',
    'ActionArgDef::toggle("extractionConfirmed",LocalizedLabel::native("Extraction Confirmed","Absaugung bestätigt")).required()',
].join(",");
const contracts=s=>inject(s,'"armScrewGunDrive" => ToolExecutionContract',`            "addCncRouterBallEngraving" => ToolExecutionContract::bounded_first_step(8_192,64,1,16_384,7_500),
            "armCncRouterBallEngraving" => ToolExecutionContract::bounded_first_step(8_192,64,1,16_384,7_500),`);
function forms(s) {
    s=inject(s,'.action_with(ActionDefinition::new("armScrewGunDrive"',`            .mutation_command("addCncRouterBallEngraving",LocalizedLabel::native("Engrave Ball-nose Dimple","Kugelgravur ausführen"),"document")
            .action_with(ActionDefinition::new("armCncRouterBallEngraving",LocalizedLabel::native("Set Vacuum and Extraction for Engraving","Vakuum und Absaugung für Gravur bestätigen"),ActionKind::View,"placement"))`);
    return inject(s,'.action_args("armScrewGunDrive"',`            .command_args("addCncRouterBallEngraving",vec![${base},${position},${support}])
            .action_args("armCncRouterBallEngraving",vec![${base},${support}])`);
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
