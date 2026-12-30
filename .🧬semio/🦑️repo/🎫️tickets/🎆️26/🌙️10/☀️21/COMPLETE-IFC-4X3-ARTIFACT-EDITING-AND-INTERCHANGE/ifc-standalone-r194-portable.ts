import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve,relative,sep} from "node:path";
import {sourceFile,lProfileSource} from "./ifc-l-profile-overlay.ts";

const digest=(body:string)=>createHash("sha256").update(body).digest("hex");
export const prototype=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const updates=new Map<string,string>();
const sources=[[sourceFile,"6aed8d3c52722c8d5fcc0a735db9b3a4b1ca4be923099fc3d608dbeb2ae2d8d3","6bd5cb40aa44fb2280f33443e4dc0ee257346e7607800e5cba0eaecea7660fa1",lProfileSource]] as const;
export const plan=sources.map(([path,before,after,transform])=>{
  const original=readFileSync(path,"utf8");
  assert.equal(digest(original),before,path);
  const updated=transform(original);
  assert.equal(digest(updated),after,path);
  updates.set(path,updated);
  return {file:relative(process.cwd(),path).split(sep).join("/"),before,after,bytes:Buffer.byteLength(updated)};
});
if(import.meta.main) {
  const receipt=JSON.stringify({version:1,scope:"ifc-standalone-l-profile",files:plan},null,2)+"\n";
  await Bun.write(process.argv[2]!,receipt);
  console.log(digest(receipt));
}
