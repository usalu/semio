import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve,relative,sep} from "node:path";
import {geometryFile,hollowCircleGeometrySource,circleFile,hollowCircleExtrusionSource,csgFile,hollowCircleCsgSource,circularFile,hollowCircleCircularSource} from "./ifc-hollow-circle-overlay.ts";

const digest=(body:string)=>createHash("sha256").update(body).digest("hex");
export const prototype=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const updates=new Map<string,string>();
const sources=[
  [geometryFile,"bc79398ca14c6405ae204ad1b3242a780ba8dc74f573625e5dd95c4a52b36f44","f2412e0c15adb1bc9dde37de7ea89347f64bbf10458841e25c27518f97c5866f",hollowCircleGeometrySource],
  [circleFile,"175900dafde83d693b9ae66eb9e1b96098ec481cd2082aa88a46c4b1721a18fd","a4aef3c4afd2ab61e95ad75869ad0c374c3c84d3e3998f71dac4bb7473a7860d",hollowCircleExtrusionSource],
  [csgFile,"efac1b0a23624c60e51b047a2c8296204cc94f4b6fd29616fbf8f9a1fe72b8bd","63010a84a6cc4baa3c36819bfc4164304d9e2d4f51ac9974754e4f5f90bd7e22",hollowCircleCsgSource],
  [circularFile,"0b81e5db9134756bd9103d57d26ae3df6060667e7324c9050ef86431127092f5","bd2469eae5b3febf85ef427ae4039afe4580c0d71217bfceeb6bd9cbd3d239b1",hollowCircleCircularSource]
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
  const receipt=JSON.stringify({version:1,scope:"ifc-standalone-hollow-circle",files:plan},null,2)+"\n";
  await Bun.write(process.argv[2]!,receipt);
  console.log(digest(receipt));
}
