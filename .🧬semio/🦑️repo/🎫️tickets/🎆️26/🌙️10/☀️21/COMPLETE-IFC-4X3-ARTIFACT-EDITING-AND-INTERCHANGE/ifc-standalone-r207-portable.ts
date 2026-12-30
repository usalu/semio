import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve,relative,sep} from "node:path";
import {geometryFile,triangulatedFile,pins,repairGeometrySource,repairTriangulatedSource} from "./ifc-infra-752-repair-overlay.ts";

const digest=(body:string)=>createHash("sha256").update(body).digest("hex");
export const prototype=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const updates=new Map<string,string>();
const sources=[
  [geometryFile,"cc29edf7e0edaa420daa9dbc0e2da7a3d4077817bfc9331cb882119f8d058f09",repairGeometrySource],
  [triangulatedFile,"0b9658fb97b79242ec1a314047d2219fe29bce3fa73439bd0995aa1517d32784",repairTriangulatedSource],
] as const;
export const plan=sources.map(([path,after,transform])=>{
  const original=readFileSync(path,"utf8"),before=pins.get(path);
  assert.equal(digest(original),before,path);
  const updated=transform(original);
  assert.equal(digest(updated),after,path);
  updates.set(path,updated);
  return {file:relative(process.cwd(),path).split(sep).join("/"),before,after,bytes:Buffer.byteLength(updated)};
});
if(import.meta.main) {
  const receipt=JSON.stringify({version:1,scope:"ifc-standalone-terrain-preview-repair",files:plan},null,2)+"\n";
  await Bun.write(process.argv[2]!,receipt);
  console.log(digest(receipt));
}
