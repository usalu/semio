import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve,relative,sep} from "node:path";
import {geometryFile,circleFile,typeFile,ellipseGeometrySource,ellipseCircleSource,ellipseTypeSource} from "./ifc-ellipse-profile-overlay.ts";

const digest=(body:string)=>createHash("sha256").update(body).digest("hex");
export const prototype=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const updates=new Map<string,string>();
const sources=[
  [geometryFile,"062b797eb377ef24a73b8c819a71118e1b4018e51314237736db7421c94b3168","bc79398ca14c6405ae204ad1b3242a780ba8dc74f573625e5dd95c4a52b36f44",ellipseGeometrySource],
  [circleFile,"69be2de1c0e9289dca161dfd2ceeeeba423b5517c7c371168d55501a76073aaa","175900dafde83d693b9ae66eb9e1b96098ec481cd2082aa88a46c4b1721a18fd",ellipseCircleSource],
  [typeFile,"bef061d2597301ba906b98b2eb84bca948419d8fad425ec9a4549771a84b81e3","d7c038ffbdf83c16e5d828aea659fa41a6289561c7f169cabad6d6b84c4c77f2",ellipseTypeSource],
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
  const receipt=JSON.stringify({version:1,scope:"ifc-standalone-ellipse-profiles",files:plan},null,2)+"\n";
  await Bun.write(process.argv[2]!,receipt);
  console.log(digest(receipt));
}
