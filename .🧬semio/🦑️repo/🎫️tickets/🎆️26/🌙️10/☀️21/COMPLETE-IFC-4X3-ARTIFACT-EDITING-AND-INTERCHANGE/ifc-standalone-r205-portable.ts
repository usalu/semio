import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve,relative,sep} from "node:path";
import {preimage,snapOcclusionSource,sourceFile} from "./ifc-measure-snap-occlusion-overlay.ts";
import {tGeometryFile,tGeometryPreimage,tProfileSource} from "./ifc-t-profile-overlay.ts";

const digest=(body:string)=>createHash("sha256").update(body).digest("hex");
export const prototype=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const updates=new Map<string,string>();
const sources=[
  [sourceFile,preimage,"9912f826c4fd0432e338aa9cd24468354e7dedab529e5c5175d4caf2ea1f5d9c",snapOcclusionSource],
  [tGeometryFile,tGeometryPreimage,"4491c73172f37dd50f1c720d339afd944d2fec43b3f1dc6dbbf9c88ffd9d125f",tProfileSource],
] as const;
export const plan=sources.map(([path,before,after,transform])=>{
  const original=readFileSync(path,"utf8");
  assert.equal(digest(original),before,path);
  const updated=transform(original);
  assert.equal(digest(updated),after,path);
  updates.set(path,updated);
  return {file:relative(process.cwd(),path).split(sep).join("/"),before,after,bytes:Buffer.byteLength(updated)};
});
if(import.meta.main) {
  const receipt=JSON.stringify({version:1,scope:"ifc-standalone-t-profile-and-safe-snapping",files:plan},null,2)+"\n";
  await Bun.write(process.argv[2]!,receipt);
  console.log(digest(receipt));
}
