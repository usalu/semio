/** 📐 Guards the exact IFC4 signed length source transformations for R281. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {lengthIntegrationUpdates} from "./ifc4-length-integration-overlay.ts";

const marker="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/";
const prototype=resolve(marker,"🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(prototype,"app.ts"),html=join(prototype,"index.html"),build=join(prototype,"build.ts");
export const scope="ifc-standalone-ifc4-signed-length";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
const frozen=readFileSync(join(import.meta.dirname,"ifc4-length-release-plan.json"));
assert.equal(hash(frozen),"47f49cc56e863351e6fe7edb65a51bd14f12c434267221c853758b4b34c43317");
const entries=JSON.parse(frozen.toString("utf8")) as {path:string;before:string|null;after:string;bytes:number}[];
export const updates=lengthIntegrationUpdates();
export const plan=entries.map(({path,before,after,bytes})=>{
  const normalized=path.replaceAll("\\","/");
  const start=normalized.indexOf(marker);
  assert.ok(start>=0);
  const file=normalized.slice(start),full=resolve(file);
  const value=updates.get(full);
  assert.ok(value!==undefined);
  assert.equal(existsSync(full)?hash(readFileSync(full)):null,before,file);
  assert.equal(hash(value),after,file);
  assert.equal(Buffer.byteLength(value),bytes,file);
  return {file,before,after,bytes};
});
assert.equal(new Set(plan.map(row=>row.file)).size,updates.size);
