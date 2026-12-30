import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,relative,resolve,sep} from "node:path";
import {plugin} from "bun";
const file=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry/revolve.ts"), original=readFileSync(file,"utf8");
const digest=(s:string)=>createHash("sha256").update(s).digest("hex");
assert.equal(digest(original),"00dbddea3dc657a4f2a378e78bb331a976d8c07473eba1c95e0ddfbd9f02b51b");
const transformations: ReadonlyArray<readonly [string,string]> = [
 ["Bounded partial revolution","Bounded revolution"],
 ['!(angle>0&&angle<2*Math.PI)','!(angle>0&&angle<=2*Math.PI)'],
 ['Finite positive partial angle and an in-plane axis are required','Finite positive angle of at most one turn and an in-plane axis are required'],
 [
  "const full=ifcCircleSegments(bound,policy),segments=Math.max(1,Math.ceil(full*angle/(2*Math.PI)*(1+8*Number.EPSILON))),trianglesCount=2*(n-2)+2*n*segments,values=3*n*(segments+1)+6*trianglesCount;",
  "const full=ifcCircleSegments(bound,policy),closed=angle===2*Math.PI;\n const segments=closed?full:Math.max(1,Math.ceil(full*angle/(2*Math.PI)*(1+8*Number.EPSILON)));\n const layers=closed?segments:segments+1,trianglesCount=(closed?0:2*(n-2))+2*n*segments,values=3*n*layers+6*trianglesCount;"
 ],
 [
  "const caps=yield* triangulateRingsSteps(points,[points.map((_,i)=>i)]),positions:",
  "const caps=closed?[]:yield* triangulateRingsSteps(points,[points.map((_,i)=>i)]),positions:"
 ],
 ["for(let layer=0;layer<=segments;layer++)", "for(let layer=0;layer<layers;layer++)"],
 [
  "r=(layer+1)*count+b,t=(layer+1)*count+a;",
  "next=(layer+1)%layers,r=next*count+b,t=next*count+a;"
 ],
];
let next=original;
for(const [before,after] of transformations){assert.equal(next.split(before).length,2,before);next=next.replace(before,()=>after);}
export const updates=new Map([[file,next]]);
export const plan=[{file:relative(process.cwd(),file).split(sep).join("/"),before:digest(original),after:digest(next),bytes:Buffer.byteLength(next)}];
export function register(){
  plugin({name:"ifc-full-revolve",setup(builder){
    builder.onLoad({filter:/revolve[.]ts$/},args=>resolve(args.path)===file?{contents:next,loader:"ts",resolveDir:dirname(file)}:undefined);
  }});
}
if(import.meta.main)console.log(JSON.stringify({version:1,scope:"ifc4x3-full-revolve-preview",files:plan}));
