/** 🧬 Stages the reviewed IFC2x3 local-identifier copy and edit workflow. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstatSync,readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {forkUiUpdates} from "./ifc2x3-shared-fork-ui-r251-overlay.ts";
import sourcePins from "./ifc-r252-frozen-source.json";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-ifc2x3-identifier-local-copy";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
assert.equal(hash(readFileSync(join(import.meta.dirname,"ifc2x3-shared-fork-ui-r251-overlay.ts"))),"d3d5600394070b4b6f41f8edc0959e31f91640457937be6cd934e43f1818f6b6");
const frozen=forkUiUpdates();
assert.equal(frozen.size,12);
assert.equal(sourcePins.length,12);
export const updates=new Map<string,string>();
export const plan=sourcePins.map(entry=>{
  const path=resolve(entry.file),current=lstatSync(path,{throwIfNoEntry:false});
  assert.ok(path.length<=256 && (!current||current.isFile()),entry.file);
  const bytes=frozen.get(path);
  assert.notEqual(bytes,undefined,entry.file);
  assert.equal(current?hash(readFileSync(path)):null,entry.before,entry.file);
  assert.equal(hash(bytes!),entry.after,entry.file);
  updates.set(path,bytes!);
  return {...entry,bytes:Buffer.byteLength(bytes!)};
});
assert.equal(updates.size,frozen.size);
