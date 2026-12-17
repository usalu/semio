import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { parse as parseGraphQL } from "graphql";
import protobuf from "protobufjs";
import { plannedEdits } from "./compose-power-trowel-float-full.mjs";

const root="✏️s/🔌️plugins/🏭️process";
const base=root+"/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any";
const files=new Map(plannedEdits.map(([path,,after])=>[path,after]));
const read=path=>files.get(path)??readFile(path,"utf8");
const cataloguePath=category=>root+"/🧩️extensions/"+category+"/🧩️component/🔣️.json";
const rows=[
    ["🪵️wood","nailGun","nail","nailGunContact","NailGunContact",46,49,119,120],
    ["🧱️concrete","rotaryHammer","anchorHole","rotaryHammerAnchorBore","RotaryHammerAnchorBore",47,50,121,122],
    ["🔩️metal","angleGrinder","grindSlot","angleGrinderBlindSlot","AngleGrinderBlindSlot",48,51,123,124],
    ["🧱️concrete","floorSaw","jointCut","floorSawControlJoint","FloorSawControlJoint",49,52,125,126],
    ["🔩️metal","studWelder","stud","studWelderAxial","StudWelderAxial",50,53,127,128],
    ["🧱️concrete","powerTrowel","troweling","powerTrowelFloat","PowerTrowelFloat",51,54,129,130],
];
const json=JSON.parse(await read(base+"/🧬️schema/🔣️.json"));
const typed=await read(base+"/🧬️schema/📸️snapshot/🟦️.ts");
const document=await read(base+"/🧬️schema/📸️snapshot/📐️document-records/🦀️.rs");
const recipes=await read(base+"/🧬️schema/📸️snapshot/🪚️machines-and-catalogs/🦀️.rs");
const evaluation=await read(base+"/🧬️schema/💡️inferences/🌳tree/🧮️evaluation/🦀️.rs");
const nativeSqlite=await read(base+"/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs");
const sqlite=await read(base+"/🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql");
const flow=await read(base+"/🧬️schema/📸️snapshot/🔀️flow-steps/🦀️.rs");
const text=await read(base+"/🚪️io/📝️text/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs");
const snake=s=>s.replace(/[A-Z]/g,c=>"_"+c.toLowerCase());
const editor=await read(base+"/✏️editor/🦀️.rs");
const commands=await read(base+"/✏️editor/🎮️commands/🪜️step/🦀️.rs");
for(const [kind,ids] of [["editor action",Array.from(editor.matchAll(/^ {8}"([^"]+)" as "/gm),m=>m[1])],
    ["editor module",Array.from(commands.matchAll(/^pub mod (\w+)\s*\{/gm),m=>m[1])]]){
    assert(ids.length>30,kind+" census");
    assert.equal(new Set(ids).size,ids.length,kind+" duplicates: "+ids.filter((x,i)=>ids.indexOf(x)!==i));
}
const ambiguous=/(else\s*\{"[^"]*"\})\.into\(\)(?=\))/;
for(const [path,,value] of plannedEdits){
    if(!path.includes("/✏️editor/")||!path.endsWith(".rs"))continue;
    const matches=value.split("\n").map((line,i)=>[i+1,line]).filter(([,line])=>line.includes("Fault::new(")&&line.includes("if ctx.labels().is_de()")&&ambiguous.test(line));
    assert.equal(matches.length,0,"ambiguous staged Fault input in "+path+" at lines "+matches.map(([line])=>line).join(", "));
}
const layouts=Array.from(nativeSqlite.matchAll(/^\s*\("(process3_[^"]+)",\s*(\d+)\),?$/gm),m=>[m[1],Number(m[2])]);
assert(layouts.length>=131);
for(const [category,machineId,capabilityId,recipe,variant,measureTag,recipeTag,measureTable,recipeTable] of rows){
    const descriptor=JSON.parse(await read(cataloguePath(category)));
    const from=key=>descriptor[key].topicContributions.find(entry=>entry.payload?.machinesJson).payload.machinesJson;
    assert.equal(from("manifest"),from("contributions"),category);
    const capability=JSON.parse(from("manifest")).find(x=>x.id===machineId).capabilities.find(x=>x.id===capabilityId);
    assert.equal(capability.recipe.recipe,recipe);
    const bound=new Set(capability.parameters.map(p=>p.id));
    for(const [key,value] of Object.entries(capability.recipe)) if(key!=="recipe") for(const id of [value].flat()) assert(bound.has(id),machineId+" missing parameter "+id);
    const schemaMeasure=json.$defs.Process3dMeasure.oneOf.filter(x=>x.properties.measure.const===recipe);
    const schemaRecipe=json.$defs.Process3dMeasureRecipe.oneOf.filter(x=>x.properties.recipe.const===recipe);
    assert.equal(schemaMeasure.length,1,recipe+" JSON measure");
    assert.equal(schemaRecipe.length,1,recipe+" JSON recipe");
    for(const [side,arm] of [["measure",schemaMeasure[0]],["recipe",schemaRecipe[0]]]){
        const typeLine=typed.split("\n").find(x=>x.startsWith("export type Process3d"+(side==="measure"?"Measure":"MeasureRecipe")+"="));
        assert(typeLine.includes(side+':"'+recipe+'"'),recipe+" TS "+side);
        assert.equal(arm.additionalProperties,false,recipe+" JSON closed shape");
        const t=side==="measure"?measureTable:recipeTable,tag=side==="measure"?measureTag:recipeTag;
        assert.equal(layouts[t][0],"process3_"+side+"_"+snake(recipe),recipe+" "+side+" SQLite ordinal");
        assert(sqlite.includes("CREATE TABLE "+layouts[t][0]),recipe+" physical SQLite table");
        for(const parent of ["","📸️snapshot/"]){
            const graphql=parseGraphQL(await read(base+"/🧬️schema/"+parent+"🔗️.graphql"));
            const proto=protobuf.parse(await read(base+"/🧬️schema/"+parent+"🛰️.proto"));
            const union=side==="measure"?"Process3dMeasure":"Process3dMeasureRecipe";
            assert(graphql.definitions.some(x=>x.name?.value===union+variant),recipe+" GraphQL "+side);
            assert.equal(proto.root.lookupType(proto.package+"."+union).fields[recipe].id,tag,recipe+" protobuf "+side);
        }
    }
    assert(document.includes("    "+variant+" {"),recipe+" native measure record");
    assert(recipes.includes("MeasureRecipe::"+variant+" {")&&recipes.includes("ProcessMeasure::"+variant+" {"),recipe+" native recipe dispatch");
    assert(evaluation.includes("TreeMeasureKind::"+variant),recipe+" native tree/replay");
    assert(flow.includes('"'+recipe+'" =>'),recipe+" Flow decode");
    assert(text.includes("MeasureKind::"+variant),recipe+" native text census");
}
console.log("Verified six guarded candidates across installed bindings, native dispatch, Flow, SQLite, and both wire schema trees.");
