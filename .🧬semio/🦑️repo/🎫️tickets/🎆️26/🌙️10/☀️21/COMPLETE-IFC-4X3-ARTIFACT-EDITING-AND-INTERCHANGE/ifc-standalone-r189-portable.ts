import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve,relative,sep} from "node:path";
import {surfaceEdgesAppSource,surfaceEdgesRenderSource,surfaceEdgesIndexSource} from "./ifc-surface-edges-overlay.ts";

const digest=(body:string)=>createHash("sha256").update(body).digest("hex");
export const prototype=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const updates=new Map<string,string>();
const sources=[
  [resolve(prototype,"app.ts"),"4a2d0a0ccdc35c68eea57885610ded8e14c1acd1cb62482bc02e864ada197c66","7abeb448192e9344a26cfb818bd622550352185bb1ac698d5ee9fb8288bf716a",surfaceEdgesAppSource],
  [resolve(prototype,"render.ts"),"3b2604052f9523d4fb2e9d41e0c52e92078132145ac48c85af72dd2c69bafaf9","f709d810765ebd9601049e9f011e3803e81a558a6c0cd1062ef4063df4573b18",surfaceEdgesRenderSource],
  [resolve(prototype,"index.html"),"7ef081e613b630c97bed708e1adb37a8593878aa68b612f1a7c4d37c8273c010","98567054c6d0d549e90acadb7fe8e1343eafb5f69967a24a81b7993f8e389d6c",surfaceEdgesIndexSource],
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
  const receipt=JSON.stringify({version:1,scope:"ifc-standalone-surface-edges",files:plan},null,2)+"\n";
  await Bun.write(process.argv[2]!,receipt);
  console.log(digest(receipt));
}
