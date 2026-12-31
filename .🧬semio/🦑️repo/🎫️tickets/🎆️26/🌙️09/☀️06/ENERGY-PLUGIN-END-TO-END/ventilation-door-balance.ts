import { strict as assert } from "node:assert";
import { readFileSync, mkdirSync, writeFileSync } from "node:fs";
import { resolve, relative, dirname } from "node:path";
import { createHash } from "node:crypto";
import { createTwoFilesPatch, applyPatch } from "diff";
import { readPatchStageV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🩹️patch/🟦️.ts";
import { readLandPolicyV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
const root=process.cwd(), output=resolve(import.meta.dir,"🗑️generated/ventilation-door-proof"), files=new Map<string,string>();
for(const name of ["ventilation-io","gbxml-door-disposition"]) {
 const stage=readPatchStageV1(root,resolve(import.meta.dir,"🗑️generated",name),readLandPolicyV1());
 for(const [path,bytes] of stage.changeset.bytes){assert.ok(!files.has(path),`overlapping stage: ${path}`);files.set(path,new TextDecoder().decode(bytes));}
}
const unit=[...files.keys()].find(p=>p.includes("🌿️gbxml/🧪️tests/🔬️unit/🦀️.rs"))!;
const target=[...files.keys()].find(p=>p.endsWith("🚪️io/🧪️tests/🔬️round-trip/🦀️.rs"))!;
assert.ok(unit && target);
let text=files.get(unit)!;const moved:string[]=[];
for(const name of ["every_loss_is_noticed_with_type_and_name","air_change_rates_become_infiltration_weighted_by_space_volume","an_imported_gbxml_model_exports_to_energyplus_files","what_is_not_gbxml_is_refused","sliding_doors_are_not_read_as_windows"]) {
 const re=new RegExp(`\\n#\\[test\\]\\nfn ${name}\\(\\) \\{[\\s\\S]*?\\n\\}\\n`,"u");
 const match=text.match(re);assert.ok(match,`missing test ${name}`);moved.push(match[0]);text=text.replace(re,"\n");
}
files.set(unit,text);
const fixture=unit.replace("🔬️unit/🦀️.rs","🧫️fixtures/imperial-two-rooms.xml");
const fixturePath=relative(dirname(target),fixture);
const fixtureDir=dirname(fixturePath);
const manifest=target.replace("🧪️tests/🔬️round-trip/🦀️.rs","📦️packages/🦀️rust/Cargo.toml");
const originalManifest=readFileSync(resolve(root,manifest),"utf8");
assert.ok(!originalManifest.includes("semio-framework-pack-json") && !originalManifest.includes("semio-s-plugin-energy-engine-air-exchange"));
files.set(manifest,originalManifest.replace("[dev-dependencies]\n","[dev-dependencies]\nsemio-framework-pack-json = { workspace = true }\nsemio-s-plugin-energy-engine-air-exchange = { workspace = true }\n"));
const lock=resolve(root,dirname(manifest),"../../../../../../..","Cargo.lock"),lockPath=relative(root,lock),originalLock=readFileSync(lock,"utf8");
const pattern=/\[\[package\]\]\nname = "semio-s-artifact-energy-model-io"\n[\s\S]*?\n\]/u;const entry=originalLock.match(pattern)?.[0];assert.ok(entry);assert.ok(!entry.includes(' "semio-framework-pack-json",')&&!entry.includes(' "semio-s-plugin-energy-engine-air-exchange",'));
const revised=entry.replace(' "semio-framework-pack",\n',' "semio-framework-pack",\n "semio-framework-pack-json",\n').replace(' "semio-s-artifact-stdio-semio-table-model",\n',' "semio-s-artifact-stdio-semio-table-model",\n "semio-s-plugin-energy-engine-air-exchange",\n');assert.notEqual(revised,entry);files.set(lockPath,originalLock.replace(entry,revised));
for(let i=0;i<moved.length;i++) moved[i]=moved[i]!.replace("../🧫️fixtures/air-changes.xml",fixtureDir+"/air-changes.xml");
files.set(target,files.get(target)!+`\nmod gbxml_public_tests {\n    use crate::import::gbxml::{decode_model, deserialize_bytes};\n    use semio_framework_pack_json::{parse, JsonMemberPolicy, Value};\n    use semio_s_plugin_energy_engine_air_exchange::InfiltrationMethod;\n    const IMPERIAL: &str = include_str!("${fixturePath}");\n    fn expected() -> Value { parse(include_str!("${fixtureDir}/expected.json"), JsonMemberPolicy::Reject).expect("expected.json") }\n    fn close(actual: f64, expected: f64, what: &str) { assert!((actual - expected).abs() <= 1e-5 * expected.abs().max(1.0), "{what}: {actual} != {expected}"); }\n${moved.join("\n")}\n}\n`);
const hash=(v:string)=>createHash("sha256").update(v).digest("hex"),rows=[],patches=[];
for(const [path,after] of files){const before=readFileSync(resolve(root,path),"utf8");let patch=createTwoFilesPatch(`a/${path}`,`b/${path}`,before,after,"","").replace(/^={3,}\n/u,`diff --git a/${path} b/${path}\n`).replace(/^(--- a\/[^\n]*?)\t\n/gmu,"$1\n").replace(/^(\+\+\+ b\/[^\n]*?)\t\n/gmu,"$1\n");assert.equal(applyPatch(before,patch,{fuzzFactor:0}),after);rows.push({path,pre:hash(before),post:hash(after)});patches.push(patch);}
const inputs=["imperial-two-rooms.xml","air-changes.xml","expected.json"].map(name=>{const path=relative(root,resolve(root,dirname(target),fixtureDir,name));return {path,sha256:hash(readFileSync(resolve(root,path),"utf8"))};});
const patch=patches.join("");mkdirSync(output,{recursive:true});writeFileSync(resolve(output,"changes.patch"),patch);writeFileSync(resolve(output,"patch-stage.json"),JSON.stringify({version:1,lane:"vent-door",patch:"changes.patch",patchSha256:hash(patch),files:rows,inputs},null,2)+"\n");
const checked=readPatchStageV1(root,output,readLandPolicyV1());checked.verify();checked.verifyInputs(root);console.log(JSON.stringify({patch:hash(patch),moved:moved.length,fixturePath,files:rows.length}));
