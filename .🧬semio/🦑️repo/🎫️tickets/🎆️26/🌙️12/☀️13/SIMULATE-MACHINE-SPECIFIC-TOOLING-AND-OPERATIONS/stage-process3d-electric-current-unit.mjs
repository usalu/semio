import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";

const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any";
const prefix=globalThis.studWelderPrefix;
const plannedEdits=[];
function once(value,anchor,replacement) {
    assert.equal(value.split(anchor).length,2,anchor);
    return value.replace(anchor,()=>replacement);
}
async function edit(part,rewrite) {
    const path=root+"/"+part;
    const before=prefix?.get(path)??await readFile(path,"utf8");
    plannedEdits.push([path,before,rewrite(before)]);
}
function addVariant(value) {
    return once(value,"VOLUME_FLOW }","VOLUME_FLOW ELECTRIC_CURRENT }");
}
function addProto(value) {
    return once(value,"  PROCESS3D_PARAMETER_UNIT_VOLUME_FLOW = 11;","  PROCESS3D_PARAMETER_UNIT_VOLUME_FLOW = 11;\n  PROCESS3D_PARAMETER_UNIT_ELECTRIC_CURRENT = 12;");
}
for(const prefix of ["🧬️schema/","🧬️schema/📸️snapshot/"]){
    await edit(prefix+"🔗️.graphql",addVariant);
    await edit(prefix+"🛰️.proto",addProto);
}
for(const part of ["🧬️schema/🔣️.json","🧬️schema/🧬️mutations/🏭create-machine/🧬️schema/🔣️.json","🧬️schema/🧬️mutations/🔁replace-machine/🧬️schema/🔣️.json"]){
    await edit(part,value=>{
        const anchor=value.split("\n").find(x=>x.trim()==='"volumeFlow"');
        return once(value,anchor,anchor+",\n"+anchor.replace("volumeFlow","electricCurrent"));
    });
}
await edit("🧬️schema/📸️snapshot/🪚️machines-and-catalogs/🦀️.rs",value=>{
    value=once(value,"    VolumeFlow,\n}","    VolumeFlow,\n    ElectricCurrent,\n}");
    value=once(value,'            ParameterUnit::VolumeFlow => "volumeFlow",','            ParameterUnit::VolumeFlow => "volumeFlow",\n            ParameterUnit::ElectricCurrent => "electricCurrent",');
    return once(value,'                "volumeFlow" => Ok(ParameterUnit::VolumeFlow),','                "volumeFlow" => Ok(ParameterUnit::VolumeFlow),\n                "electricCurrent" => Ok(ParameterUnit::ElectricCurrent),');
});
await edit("🧬️schema/📸️snapshot/🟦️.ts",value=>{
    value=once(value,'|"volumeFlow";','|"volumeFlow"|"electricCurrent";');
    return once(value,',"volumeFlow"];',',"volumeFlow","electricCurrent"];');
});
await edit("🚪️io/🪶️sqlite/📸️snapshot/🟦️.ts",value=>once(value,',"volumeFlow"]',',"volumeFlow","electricCurrent"]'));
await edit("🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs",value=>{
    value=once(value,'        ParameterUnit::VolumeFlow => "volumeFlow",','        ParameterUnit::VolumeFlow => "volumeFlow",\n        ParameterUnit::ElectricCurrent => "electricCurrent",');
    return once(value,'        "volumeFlow" => Ok(ParameterUnit::VolumeFlow),','        "volumeFlow" => Ok(ParameterUnit::VolumeFlow),\n        "electricCurrent" => Ok(ParameterUnit::ElectricCurrent),');
});
await edit("🧬️schema/💡️inferences/📋️capability-rules/🦀️.rs",value=>once(value,
    '        ParameterUnit::VolumeFlow => format!("{}mL/s", trimmed(value * 1.0e6, 2)),',
    '        ParameterUnit::VolumeFlow => format!("{}mL/s", trimmed(value * 1.0e6, 2)),\n        ParameterUnit::ElectricCurrent => format!("{}A", trimmed(value, 2)),'));
await edit("🧬️schema/💡️inferences/🧪️tests/🔬️rules/🦀️.rs",value=>{
    value=once(value,'        ParameterUnit::VolumeFlow => "volumeFlow",','        ParameterUnit::VolumeFlow => "volumeFlow",\n        ParameterUnit::ElectricCurrent => "electricCurrent",');
    return once(value,'    assert_eq!(format_unit_value(0.00005, ParameterUnit::VolumeFlow), "50mL/s");',
        '    assert_eq!(format_unit_value(0.00005, ParameterUnit::VolumeFlow), "50mL/s");\n    assert_eq!(format_unit_value(525.5, ParameterUnit::ElectricCurrent), "525.5A");');
});
await edit("✏️editor/📌️panels/👁️preview/🦀️.rs",value=>{
    value=once(value,'        ParameterUnit::VolumeFlow => Some("mL/s"),','        ParameterUnit::VolumeFlow => Some("mL/s"),\n        ParameterUnit::ElectricCurrent => Some("A"),');
    value=once(value,'        ParameterUnit::VolumeFlow => 1.0e6,','        ParameterUnit::VolumeFlow => 1.0e6,\n        ParameterUnit::ElectricCurrent => 1.0,');
    return once(value,'| ParameterUnit::VolumeFlow => 2,','| ParameterUnit::VolumeFlow | ParameterUnit::ElectricCurrent => 2,');
});
for(const [path,,value] of plannedEdits){
    assert(Buffer.byteLength(resolve(path))<=256,path);
    if(path.endsWith(".json")) JSON.parse(value);
    if(!path.endsWith(".rs")) continue;
    const fmt=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe"});
    assert.equal(fmt.exitCode,0,path+" "+fmt.stderr.toString());
}
console.log("Electric current unit staged in "+plannedEdits.length+" Process3D projections.");
export {plannedEdits};
