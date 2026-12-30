import {readFileSync} from "node:fs";
import {applyPatch,parsePatch} from "diff";
import Ajv from "ajv";
import assert from "node:assert/strict";
const root="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const old=root+"🧪️tests/🔬️unit/🔍️inspector-and-verb-laws/🦀️.rs", target=root+"🔍️inspector/🧪️tests/🔬️unit/🦀️.rs";
const original=readFileSync(old,"utf8"), assembled=new Map<string,string>();
for(const p of parsePatch(readFileSync(import.meta.dir+"/e4-inspector-owner-test-expanded.patch","utf8"))){const path=p.newFileName!.replace(/^b\//u,"");const before=p.oldFileName==="/dev/null"?"":readFileSync(path,"utf8");const after=applyPatch(before,p);assert.notEqual(after,false,path);assembled.set(path,after as string)}
const schema={type:"array",minItems:16,maxItems:16,uniqueItems:true,items:{type:"string",pattern:"^[a-z][a-z0-9_]+$"}};
const names=JSON.parse(readFileSync(import.meta.dir+"/e4-inspector-relocation-cases.json","utf8"));assert.ok(new Ajv().validate(schema,names));
for(const name of names){const re=new RegExp(`^#\\[semio_framework_async_macros::async_test\\]\\nasync fn ${name}\\(\\)[\\s\\S]*?^\\}\\n`,"m");const before=original.match(re)?.[0],after=assembled.get(target)?.match(re)?.[0];assert.ok(before,name);assert.equal(after,before.replaceAll("crate::editor_commands::surface_roughness_id","semio_s_artifact_energy_model_editor_commands::surface_roughness_id"),name);assert.equal(assembled.get(old)?.match(re),null,name)}
console.log(`PASS Ajv fixture and ${names.length} independently compared moved test bodies`);
