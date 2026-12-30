/** 🛤️ Freezes native IFC4.3 gradient section geometry and both preview entry points. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {gradientMeshUpdates} from "./ifc-section-gradient-mesh-overlay.ts";
import {typedSource} from "./ifc-snapshot-native-typed-overlay.ts";

const directory=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(directory,"app.ts"),html=join(directory,"index.html"),build=join(directory,"build.ts");
export const scope="ifc-standalone-gradient-sections";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
export const updates=gradientMeshUpdates();
const helper=join(directory,"preview-batches.ts"),source=readFileSync(helper,"utf8");
const hardened="867e8f7a67e39cb1577e821ce61b73ed6813527a324c3862e909c0fe3850debc";
if(hash(source)!==hardened){
  assert.equal(hash(source),"6f55d91f79f863a7576da25fbfdaa14bbcebbd9df99889f00616ae739f3ef8b0");
  const result=typedSource(source);
  assert.equal(hash(result),hardened);
  updates.set(helper,result);
}
export const plan=[...updates].map(([file,result])=>({file:relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/"),before:existsSync(file)?hash(readFileSync(file)):null,after:hash(result),bytes:Buffer.byteLength(result)}));
