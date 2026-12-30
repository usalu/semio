import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,relative,resolve,sep} from "node:path";
import {geometryFile,typeFile,csgFile,sweptDiskGeometrySource,sweptDiskTypeSource,sweptDiskCsgSource} from "./ifc-swept-disk-overlay.ts";

const sha=(body:string)=>createHash("sha256").update(body).digest("hex");
export const prototype=resolve(dirname(geometryFile),"../🧪️prototype");
const files=[
  [geometryFile,sweptDiskGeometrySource,"0dd47f8f725f515c3356bbbea2e594afac2f1a0561e3480f0d5ea849b984f5d9","062b797eb377ef24a73b8c819a71118e1b4018e51314237736db7421c94b3168"],
  [typeFile,sweptDiskTypeSource,"509ce158035b27025ff30c9a4aa30a9967592d50563e28f565fc819ddcae5e4c","bef061d2597301ba906b98b2eb84bca948419d8fad425ec9a4549771a84b81e3"],
  [csgFile,sweptDiskCsgSource,"a75eabdbdcd3bc5c507fc0eadf590a02cf557a0c41e3369150f6bd8782c068ef","efac1b0a23624c60e51b047a2c8296204cc94f4b6fd29616fbf8f9a1fe72b8bd"],
] as const;
export const updates=new Map<string,string>();
export const plan=files.map(([file,transform,before,after])=>{
  const source=readFileSync(file,"utf8");
  assert.equal(sha(source),before,file);
  const target=transform(source);
  assert.equal(sha(target),after,file);
  updates.set(file,target);
  return {file:relative(process.cwd(),file).split(sep).join("/"),before,after,bytes:Buffer.byteLength(target)};
});
if(import.meta.main) {
  const body=JSON.stringify({version:1,scope:"ifc-standalone-straight-swept-disks",files:plan},null,2)+"\n";
  await Bun.write(process.argv[2]!,body);
  console.log(sha(body));
}
