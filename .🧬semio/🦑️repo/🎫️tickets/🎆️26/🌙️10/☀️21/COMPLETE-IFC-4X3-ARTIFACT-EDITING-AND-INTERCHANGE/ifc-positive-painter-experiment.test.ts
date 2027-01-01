/** 🧪 Compares native draw calls with a Three.js normal oracle and stale-owner repaint. */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {Triangle,Vector3} from "three";
import cases from "./ifc-positive-painter-cases.json";
import schema from "./ifc-positive-painter-cases.schema.json";
import {makePositiveSolidFixture} from "./ifc-positive-solid-fixture.ts";
import {positiveTexturePixels,provePositiveTypeTexture} from "./ifc-positive-preview-proof.ts";
import {positivePainterExperiment} from "./ifc-positive-painter-experiment.ts";
import {parseIfc4x3Step} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import {clipSectionTriangle} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/section.ts";
import {previewProjection} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/render.ts";
import {previewIfc4x3Type} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/type-preview.ts";

test("native positive draw calls follow independent normals and become neutral when owner expires",async()=>{
 expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
 const source=await makePositiveSolidFixture(),parsed=await parseIfc4x3Step(source),mesh=(await previewIfc4x3Type(parsed,43n)).artifact![0]!;
 let current=true;const owner=(await provePositiveTypeTexture(source,mesh,{signal:new AbortController().signal,isCurrent:()=>current}))!;
 const camera=cases.camera,eye=new Vector3(Math.sin(camera.yaw)*Math.cos(camera.pitch),Math.cos(camera.yaw)*Math.cos(camera.pitch),Math.sin(camera.pitch));
 let positive=0,negative=0;for(let i=0;i<mesh.indices.length;i+=3){const v=mesh.indices.slice(i,i+3).map(n=>new Vector3(...mesh.positions[n]!)) as [Vector3,Vector3,Vector3];if(new Triangle(...v).getNormal(new Vector3()).dot(eye)>0)positive++;else negative++;}
 expect([positive,negative]).toEqual([cases.positive,cases.negative]);
 let bytes=new Uint8ClampedArray(16),draws=0,fills=0;
 const pixelContext={createImageData:()=>({data:new Uint8ClampedArray(16)}),putImageData:(data:{data:Uint8ClampedArray})=>{bytes=data.data.slice()},getImageData:()=>({data:bytes})};
 const prior=globalThis.document;Object.assign(globalThis,{document:{createElement:()=>({width:0,height:0,getContext:()=>pixelContext})}});
 try{
 const ctx=new Proxy({miterLimit:10,drawImage:()=>{draws++},fill:()=>{fills++}}, {get:(target,key)=>key in target?Reflect.get(target,key):()=>{}}) as unknown as CanvasRenderingContext2D;
 const frame={view:{meshes:[mesh],center:[0,0,0] as [number,number,number],radius:2},camera,width:640,height:480,pixelRatio:1,selected:"",surfaceEdges:false,identify:()=>undefined};
 const painter=positivePainterExperiment(ctx,frame,mesh,owner,()=>current)!;expect(painter.count).toBe(12);painter.paint();expect(draws).toBe(positive);expect(fills).toBe(negative);
 bytes[0]=0;draws=0;fills=0;painter.paint();expect(draws).toBe(0);expect(fills).toBe(12);
 bytes[0]=255;current=false;draws=0;fills=0;painter.paint();expect(draws).toBe(0);expect(fills).toBe(12);
 }finally{Object.assign(globalThis,{document:prior});}
});

test("section fragments preserve clipped UV and expiry during a repaint fences later faces",async()=>{
 const source=await makePositiveSolidFixture(),parsed=await parseIfc4x3Step(source),mesh=(await previewIfc4x3Type(parsed,43n)).artifact![0]!;
 let current=true;const owner=(await provePositiveTypeTexture(source,mesh,{signal:new AbortController().signal,isCurrent:()=>current}))!;
 let bytes=new Uint8ClampedArray(16),draws=0,fills=0,transforms=0;
 const pixelContext={createImageData:()=>({data:new Uint8ClampedArray(16)}),putImageData:(data:{data:Uint8ClampedArray})=>{bytes=data.data.slice()},getImageData:()=>({data:bytes})};
 const prior=globalThis.document;Object.assign(globalThis,{document:{createElement:()=>({width:0,height:0,getContext:()=>pixelContext})}});
 try{
 const ctx=new Proxy({miterLimit:10,drawImage:()=>{draws++;current=false},fill:()=>{fills++},setTransform:(...args:number[])=>{expect(args.every(Number.isFinite)).toBe(true);transforms++}}, {get:(target,key)=>key in target?Reflect.get(target,key):()=>{}}) as unknown as CanvasRenderingContext2D;
 const frame={view:{meshes:[mesh],center:[0,0,0] as [number,number,number],radius:2},camera:cases.camera,width:640,height:480,pixelRatio:1,selected:"",surfaceEdges:false,identify:()=>undefined,section:{axis:"x",side:"positive",offset:0} as const};
 const painter=positivePainterExperiment(ctx,frame,mesh,owner,()=>current)!;expect(painter.count).toBeGreaterThan(0);painter.paint();expect(draws).toBe(1);expect(transforms).toBe(1);expect(fills).toBe(painter.count-1);
 }finally{Object.assign(globalThis,{document:prior});}
});

test("clipped native affine maps independently interpolated Three.js barycentrics to projected corners",async()=>{
 const source=await makePositiveSolidFixture(),parsed=await parseIfc4x3Step(source),mesh=(await previewIfc4x3Type(parsed,43n)).artifact![0]!,owner=(await provePositiveTypeTexture(source,mesh,{signal:new AbortController().signal,isCurrent:()=>true}))!,payload=positiveTexturePixels(owner,mesh)!;
 let bytes=new Uint8ClampedArray(16);const transforms:number[][]=[];
 const pixelContext={createImageData:()=>({data:new Uint8ClampedArray(16)}),putImageData:(data:{data:Uint8ClampedArray})=>{bytes=data.data.slice()},getImageData:()=>({data:bytes})};
 const prior=globalThis.document;Object.assign(globalThis,{document:{createElement:()=>({width:0,height:0,getContext:()=>pixelContext})}});
 try{
 const ctx=new Proxy({miterLimit:10,setTransform:(...v:number[])=>{transforms.push(v)}},{get:(target,key)=>key in target?Reflect.get(target,key):()=>{}}) as unknown as CanvasRenderingContext2D;
 const section={axis:"x",side:"positive",offset:0} as const,frame={view:{meshes:[mesh],center:[0,0,0] as [number,number,number],radius:2},camera:cases.camera,width:640,height:480,pixelRatio:1,selected:"",surfaceEdges:false,identify:()=>undefined,section};
 positivePainterExperiment(ctx,frame,mesh,owner,()=>true)!.paint();
 const eye=new Vector3(Math.sin(cases.camera.yaw)*Math.cos(cases.camera.pitch),Math.cos(cases.camera.yaw)*Math.cos(cases.camera.pitch),Math.sin(cases.camera.pitch)),project=previewProjection(frame).project;let expected=0;
 for(let offset=0;offset<mesh.indices.length;offset+=3){
  const points=mesh.indices.slice(offset,offset+3).map(n=>mesh.positions[n]!) as [[number,number,number],[number,number,number],[number,number,number]],v=points.map(p=>new Vector3(...p)) as [Vector3,Vector3,Vector3],triangle=new Triangle(...v);
  if(triangle.getNormal(new Vector3()).dot(eye)<=0)continue;
  for(const fragment of clipSectionTriangle(points,section)){
   const pairs=fragment.map(row=>{const weights=triangle.getBarycoord(new Vector3(...row.position),new Vector3())!,uv=[0,0];for(let i=0;i<3;i++){uv[0]+=weights.getComponent(i)*payload.corners[offset+i]![0]*payload.width;uv[1]+=weights.getComponent(i)*payload.corners[offset+i]![1]*payload.height;}return {uv,screen:project(row.position)};});
   const matches=transforms.filter(m=>pairs.every(({uv,screen})=>Math.abs(m[0]!*uv[0]!+m[2]!*uv[1]!+m[4]!-screen[0])<1e-8&&Math.abs(m[1]!*uv[0]!+m[3]!*uv[1]!+m[5]!-screen[1])<1e-8));
   expect(matches.length).toBeGreaterThan(0);expected++;
  }
 }
 expect(expected).toBeGreaterThan(0);expect(transforms.length).toBe(expected);
 }finally{Object.assign(globalThis,{document:prior});}
});
