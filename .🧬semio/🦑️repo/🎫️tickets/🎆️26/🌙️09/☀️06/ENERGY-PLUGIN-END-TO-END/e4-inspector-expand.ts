import {readFileSync,writeFileSync} from "node:fs";
import {applyPatch,createTwoFilesPatch,parsePatch} from "diff";
import assert from "node:assert/strict";
const ticket=import.meta.dir,patches=parsePatch(readFileSync(ticket+"/e4-inspector-owner-test.patch","utf8"));
const base="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const old=base+"🧪️tests/🔬️unit/🔍️inspector-and-verb-laws/🦀️.rs", target=base+"🔍️inspector/🧪️tests/🔬️unit/🦀️.rs";
const original=new Map<string,string>(),assembled=new Map<string,string>(),created=new Set<string>();
for(const patch of patches){
 const path=patch.newFileName!.replace(/^b\//u,"");const fresh=patch.oldFileName==="/dev/null",prior=fresh?"":readFileSync(path,"utf8"),next=applyPatch(prior,patch);
 assert.notEqual(next,false,path);original.set(path,prior);assembled.set(path,next as string);if(fresh)created.add(path);
}
let remaining=assembled.get(old)!,moved=assembled.get(target)!;
const helpers=["glazing_property","gas_property","material_property","construction_property"];
for(const name of helpers){
 const found=remaining.match(new RegExp(`^fn ${name}\\([\\s\\S]*?^\\}\\n`,"m"));assert.ok(found,name);moved+="\n"+found[0];
}
const cases=["every_glazing_and_gas_material_property_round_trips_through_the_granular_vocabulary","the_glazing_and_gas_property_verbs_refuse_the_three_bad_payloads","every_material_property_round_trips_through_the_granular_vocabulary","the_material_property_verb_refuses_the_four_bad_payloads","every_construction_property_round_trips_through_the_granular_vocabulary","the_construction_property_verb_refuses_the_four_bad_payloads","geometry_host_references_are_editable_and_admitted"];
for(const name of cases){
 const pattern=new RegExp(`^#\\[semio_framework_async_macros::async_test\\]\\nasync fn ${name}\\(\\)[\\s\\S]*?^\\}\\n`,"m");
 const found=remaining.match(pattern);assert.ok(found,name);remaining=remaining.replace(pattern,"");moved+="\n"+found[0].replaceAll("crate::editor_commands::surface_roughness_id","semio_s_artifact_energy_model_editor_commands::surface_roughness_id");
}
const needle='        _ => panic!("the inspector fixture only accepts window, surface or zone properties"),';
assert.ok(moved.includes(needle));moved=moved.replace(needle,`        EnergyModelEditorCommand::SetGlazingMaterialProperty { material, property, value } => rows.glazing_materials.find(|entry| entry.id.0 == *material).ok_or_else(|| target_missing("glazing material", *material)).and_then(|target| set_glazing_material_property(&target, property, value)),
        EnergyModelEditorCommand::SetGasMaterialProperty { material, property, value } => rows.gas_materials.find(|entry| entry.id.0 == *material).ok_or_else(|| target_missing("gas material", *material)).and_then(|target| set_gas_material_property(&target, property, value)),
        EnergyModelEditorCommand::SetMaterialProperty { material, property, value } => rows.materials.find(|entry| entry.id.0 == *material).ok_or_else(|| target_missing("material", *material)).and_then(|target| set_material_property(&target, property, value)),
        EnergyModelEditorCommand::SetConstructionProperty { construction, property, value } => set_construction_property(&rows, *construction, property, value),
        _ => panic!("the inspector fixture accepts supported owned properties"),`);
assembled.set(old,remaining);assembled.set(target,moved);
let output="";
for(const [path,next] of assembled)output+=createTwoFilesPatch(created.has(path)?"/dev/null":"a/"+path,"b/"+path,original.get(path)!,next,"","");
writeFileSync(ticket+"/e4-inspector-owner-test-expanded.patch",output);
console.log(`PASS ${cases.length+9} tests relocated to their property owner; paid boundary stays mounted`);
