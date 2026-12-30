import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,relative,sep} from "node:path";
import {appFile,propertyFile,typePropertyAppSource,typePropertySource} from "./ifc-type-properties-overlay.ts";

const digest=(body:string)=>createHash("sha256").update(body).digest("hex");
export const prototype=dirname(appFile);
export const updates=new Map<string,string>();
const sources=[
  [appFile,"2819c4852677d755509392e9caed33037e7356308280c5f97ba734d5984f97cf","4a2d0a0ccdc35c68eea57885610ded8e14c1acd1cb62482bc02e864ada197c66",typePropertyAppSource],
  [propertyFile,"ba17cb0d3dc30f351687b0eb4b830eba1d02f8b2eed00a6c559438256844ce34","76787320a572320810b08bbd4e6b2d0480d67827374ced1da9e0a179255c21c8",typePropertySource],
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
  const receipt=JSON.stringify({version:1,scope:"ifc-standalone-type-properties",files:plan},null,2)+"\n";
  await Bun.write(process.argv[2]!,receipt);
  console.log(digest(receipt));
}
