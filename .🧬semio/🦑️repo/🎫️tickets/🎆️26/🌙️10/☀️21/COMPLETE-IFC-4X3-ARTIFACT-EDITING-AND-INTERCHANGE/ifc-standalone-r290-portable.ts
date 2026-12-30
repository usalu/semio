/** 🔄 Installs bounded snapshot transport and exact Kelvin edits as one guarded release. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {kelvinRelease} from "./ifc4-kelvin-release.ts";
import {editionSource,workerImportSource} from "./ifc-snapshot-native-worker-overlay.ts";

const directory=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(directory,"app.ts"),html=join(directory,"index.html"),build=join(directory,"build.ts");
export const scope="ifc-standalone-worker-batches-and-kelvin";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
const ownerFiles=new Map([
  ["ifc4-kelvin-release.ts","bd027e5955791a870bd98d0bf6fedb412833e6a5a95e726b7de52f7a38c8b49f"],
  ["ifc4-kelvin-release-plan.json","1485f2fcfcee8caa025a619a721c74d525cc9f6697ac08bd02b2bb52146a0abf"],
  ["ifc-snapshot-native-worker-overlay.ts","db203359fc0d797142e680073d3793294df5dd47d6f9a5699f1a8dfcd1f31915"],
  ["ifc-snapshot-native-batches.ts","6f55d91f79f863a7576da25fbfdaa14bbcebbd9df99889f00616ae739f3ef8b0"],
]);
for(const [file,expected] of ownerFiles)assert.equal(hash(readFileSync(join(import.meta.dirname,file))),expected,file);
const thermal=kelvinRelease();
assert.equal(thermal.removals.size,0);
assert.equal(thermal.updates.size,12);
export const updates=new Map([...thermal.updates].map(([file,source])=>[resolve(file),source]));
for(const [name,convert] of [["edition.ts",editionSource],["edition-worker.ts",workerImportSource]] as const){
  const file=join(directory,name),source=updates.get(file);
  assert.ok(source,name);
  updates.set(file,convert(source));
}
const helper=join(directory,"preview-batches.ts");
assert.ok(!existsSync(helper));
updates.set(helper,readFileSync(join(import.meta.dirname,"ifc-snapshot-native-batches.ts"),"utf8"));
export const plan=[...updates].map(([file,result])=>({file:relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/"),before:existsSync(file)?hash(readFileSync(file)):null,after:hash(result),bytes:Buffer.byteLength(result)}));
