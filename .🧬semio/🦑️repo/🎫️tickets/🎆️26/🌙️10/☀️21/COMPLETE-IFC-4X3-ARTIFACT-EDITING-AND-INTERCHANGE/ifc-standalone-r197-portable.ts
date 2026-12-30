import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve,relative,sep} from "node:path";
import {sourceFile} from "./ifc-scalar-source-overlay.ts";
import {scopedScalarSource,scopedScalarApp} from "./ifc-scalar-source-scoped.ts";

const digest=(body:string)=>createHash("sha256").update(body).digest("hex");
export const prototype=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const updates=new Map<string,string>();
const sources=[
  [sourceFile,"8860e55e66b241e6863fc0aaef0a2d3bd6017453b9441dcee4c2307612693ba1","afdd1eba60b5ed10d3df00cfd391df90b7db478cbafb683903f01e484aa767b9",scopedScalarSource],
  [resolve(prototype,"app.ts"),"f615be2e2efab19699bdabf601c9ce6fb2118eeb80ed9c585b7fea27c16e6956","b9b2277def27575f666d97dcc7b4ccbccf84569e79fb511d858c0c2bee5209c3",scopedScalarApp],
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
  const receipt=JSON.stringify({version:1,scope:"ifc-standalone-scalar-source",files:plan},null,2)+"\n";
  await Bun.write(process.argv[2]!,receipt);
  console.log(digest(receipt));
}
