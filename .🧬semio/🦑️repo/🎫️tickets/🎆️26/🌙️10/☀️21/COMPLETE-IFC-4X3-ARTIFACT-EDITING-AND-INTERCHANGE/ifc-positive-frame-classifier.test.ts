/** 🧪 Compares source-bound one-sided decisions to actual clipped and projected cube faces. */
import {expect,test} from "bun:test";
import {Vector3,Triangle} from "three";
import {makePositiveSolidFixture} from "./ifc-positive-solid-fixture.ts";
import {provePositiveTypeTexture} from "./ifc-positive-preview-proof.ts";
import {positiveFrameClassifier} from "./ifc-positive-frame-classifier.ts";
import {parseIfc4x3Step} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import {previewIfc4x3Type} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/type-preview.ts";
import {previewProjection,type Point} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/render.ts";
import {clipSectionTriangle} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/section.ts";

async function setup(){
 const source=await makePositiveSolidFixture();
 const parsed=await parseIfc4x3Step(source);
 const mesh=(await previewIfc4x3Type(parsed,43n)).artifact![0]!;
 const owner=await provePositiveTypeTexture(source,mesh,{signal:new AbortController().signal,isCurrent:()=>true});
 if(!owner)throw Error("Expected source-backed authority");
 const sourceFace=(offset:number)=>mesh.indices.slice(offset,offset+3).map(index=>mesh.positions[index]!) as [Point,Point,Point];
 const view={center:[0,0,0] as Point,radius:2};
 const camera={yaw:.25,pitch:.6,zoom:1,panX:0,panY:0};
 return {mesh,owner,sourceFace,frame:{view,camera,width:640,height:480}};
}

test("actual orthographic faces agree with independent Three.js outward normals",async()=>{
 const {mesh,owner,frame,sourceFace}=await setup();
 const project=previewProjection(frame).project;
 const classify=positiveFrameClassifier(owner,mesh,51n,57n,frame,()=>true)!;
 const {yaw,pitch}=frame.camera,eye=new Vector3(Math.sin(yaw)*Math.cos(pitch),Math.cos(yaw)*Math.cos(pitch),Math.sin(pitch));
 let visible=0,hidden=0;
 for(let offset=0;offset<mesh.indices.length;offset+=3){
  const vertices=sourceFace(offset);
  const vectors=vertices.map(v=>new Vector3(...v)) as [Vector3,Vector3,Vector3];
  const normal=new Triangle(...vectors).getNormal(new Vector3());
  const expected=normal.dot(eye)>0?"positive":"negative";
  const points=vertices.map(project) as [Point,Point,Point];
  expect(classify(offset,points)).toBe(expected);
  if(expected==="positive")visible++;else hidden++;
 }
 expect(visible).toBe(6);expect(hidden).toBe(6);
});

test("clipping, exact painted points, texture identity and frame ownership remain bound",async()=>{
 const {mesh,owner,frame,sourceFace}=await setup();
 const section={axis:"x",offset:0,side:"positive"} as const;
 let current=true;
 const scoped={...frame,section};
 const classify=positiveFrameClassifier(owner,mesh,51n,57n,scoped,()=>current)!;
 const project=previewProjection(frame).project;
 const offset=Array.from({length:mesh.indices.length/3},(_,i)=>i*3).find(value=>{
  const triangle=sourceFace(value);
  return triangle.some(p=>p[0]<0)&&triangle.some(p=>p[0]>0);
 })!;
 const clipped=clipSectionTriangle(sourceFace(offset),section);
 expect(clipped.length).toBeGreaterThan(0);
 const points=clipped[0]!.map(vertex=>project(vertex.position)) as [Point,Point,Point];
 expect(classify(offset,points)).not.toBe("indeterminate");
 const forged=points.map(point=>[...point]) as [Point,Point,Point];
 forged[0][0]+=.001;
 expect(classify(offset,forged)).toBe("indeterminate");
 expect(classify(offset+1,points)).toBe("indeterminate");
 expect(positiveFrameClassifier(owner,mesh,51n,61n,scoped,()=>true)).toBeUndefined();
 expect(positiveFrameClassifier(owner,mesh,51n,57n,{...frame,width:0},()=>true)).toBeUndefined();
 current=false;
 expect(classify(offset,points)).toBe("indeterminate");
 current=true;
 expect(classify(offset,points)).toBe("indeterminate");
});
