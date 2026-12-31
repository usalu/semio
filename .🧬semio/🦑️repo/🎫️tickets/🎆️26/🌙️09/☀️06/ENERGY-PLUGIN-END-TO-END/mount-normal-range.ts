import {readPatchStageV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🩹️patch/🟦️.ts";
import {readLandPolicyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
import {readFileSync,writeFileSync} from "node:fs";
import {strict as assert} from "node:assert";
import {applyPatch,parsePatch} from "diff";
const directory=import.meta.dir+"/🗑️generated/normal-range-v2";
const spec=await Bun.file(directory+"/patch-stage.json").json();
const hash=(text:string)=>new Bun.CryptoHasher("sha256").update(text).digest("hex");
const patch=readFileSync(directory+"/"+spec.patch,"utf8");
assert.equal(hash(patch),spec.patchSha256);
const discovered=readPatchStageV1(process.cwd(),directory,readLandPolicyV1());
discovered.verify();
assert.equal(discovered.changeset.entries.length,2);
const deltas=parsePatch(patch);
const changes=spec.files.map((entry:{path:string;pre:string;post:string})=>{
  const original=readFileSync(entry.path,"utf8");
  assert.equal(hash(original),entry.pre,entry.path);
  const delta=deltas.find(d=>d.oldFileName==="a/"+entry.path&&d.newFileName==="b/"+entry.path);
  assert.ok(delta);
  const changed=applyPatch(original,delta,{fuzzFactor:0});
  assert.ok(typeof changed==="string");
  assert.equal(hash(changed),entry.post,entry.path);
  return {...entry,changed};
});
for(const {path,pre} of changes) assert.equal(hash(readFileSync(path,"utf8")),pre);
for(const {path,changed,post} of changes){writeFileSync(path,changed);assert.equal(hash(readFileSync(path,"utf8")),post,path);console.log(path+" "+post);}
