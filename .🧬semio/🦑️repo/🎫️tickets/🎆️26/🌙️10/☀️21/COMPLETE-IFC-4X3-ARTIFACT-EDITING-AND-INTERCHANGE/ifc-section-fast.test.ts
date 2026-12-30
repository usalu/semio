import {expect,test} from "bun:test";
import {resolve} from "node:path";
import Ajv from "ajv/dist/2020";
import vectors from "./ifc-section-fast-cases.json";
import schema from "./ifc-section-fast.schema.json";
import frozen from "./ifc-section-fast-expected.json";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
if(process.env.IFC_SECTION_FAST_OVERLAY==="1")(await import("./ifc-section-fast-overlay.ts")).register();
const {drawPreview}=await import(resolve(root,"render.ts")), {clipSectionTriangle}=await import(resolve(root,"section.ts"));
test("neutral schema",()=>{const v=new Ajv({strict:true}).compile(schema);expect(v(vectors)).toBe(true);expect(v({...vectors,unexpected:true})).toBe(false);});
for(const row of vectors.cases)test(row.id,()=>{
 const points=row.points.map(p=>p.map(Number)) as [number[],number[],number[]],plane={axis:row.axis,side:row.side,offset:row.offset},uv=[[0,0],[1,0],[0,1]],texture=row.texture?{image:{},corners:uv}:undefined;
 const mesh={positions:points,indices:[0,1,2]},noop=()=>{},context={miterLimit:10,beginPath:noop,moveTo:noop,lineTo:noop,closePath:noop,fill:noop,stroke:noop,save:noop,clip:noop,setTransform:noop,drawImage:noop,restore:noop};
 const frame={pixelRatio:1,width:100,height:100,wireframe:false,selected:"",identify:()=>"id",section:plane,view:{meshes:[mesh],textures:texture?new Map([[mesh,texture]]):undefined,center:[0,0,0],radius:1},camera:{yaw:0,pitch:0,zoom:1,panX:0,panY:0}};
 const project=(p:number[])=>[...p] as [number,number,number];
 let expected:any,error:unknown;try{expected=clipSectionTriangle(points as any,plane as any).map((tri:any)=>({points:tri.map((v:any)=>project(v.position)),uv:row.texture?tri.map((v:any)=>[0,1].map(axis=>v.barycentric.reduce((sum:number,w:number,i:number)=>sum+w*uv[i]![axis]!,0))):undefined}));}catch(e){error=e;}
 const evaluate=()=>{const it=drawPreview(context as any,frame as any,true,project as any);let r;do{r=it.next()}while(!r.done);return r.value.map((f:any)=>({points:f.points,uv:f.uv??null,depth:f.depth,target:f.target,paint:f.paint,cornerOffset:f.cornerOffset,hasTexture:!!f.texture}));};
 const prior=(frozen as any)[row.id];if(prior.error){expect((error as Error)?.name).toBe(prior.error);expect(()=>evaluate()).toThrow((error as Error).constructor as any);return;}expect(expected.map((x:any)=>({...x,uv:x.uv??null}))).toEqual(prior.faces);expect(evaluate()).toEqual(prior.faces.map((x:any)=>({...x,depth:x.points.reduce((sum:number,p:number[])=>sum+p[2]!,0),target:"id",paint:{fill:"#78b3c9",opacity:1},cornerOffset:0,hasTexture:row.texture})));
});

test("retained faces preserve stable depth order and picking identities",()=>{const meshes=[3,1,1,2].map((z,i)=>({id:String(i),positions:[[0,0,z],[1,0,z],[0,1,z]],indices:[0,1,2]})),picked:number[]=[],noop=()=>{},context={miterLimit:10,beginPath:noop,moveTo:noop,lineTo:noop,closePath:noop,fill:noop,stroke:noop},frame={pixelRatio:1,width:100,height:100,wireframe:false,selected:"",identify:(m:any)=>m.id,section:{axis:"z",side:"positive",offset:0},pickIndex:{add:(i:number)=>picked.push(i)},view:{meshes,center:[0,0,0],radius:1},camera:{yaw:0,pitch:0,zoom:1,panX:0,panY:0}};const it=drawPreview(context as any,frame as any,true,(p:any)=>p);let result;do{result=it.next()}while(!result.done);expect(result.value.map((x:any)=>x.target)).toEqual(["1","2","3","0"]);expect(picked).toEqual([0,1,2,3]);});

test("cancel during section preparation does not paint",()=>{const positions=[[0,0,1],[1,0,1],[0,1,1]],indices=Array.from({length:1800},(_,i)=>i%3),noop=()=>{};let fills=0;const context={miterLimit:10,beginPath:noop,moveTo:noop,lineTo:noop,closePath:noop,fill:()=>fills++,stroke:noop},frame={pixelRatio:1,width:100,height:100,wireframe:false,selected:"",identify:()=>undefined,section:{axis:"z",side:"positive",offset:0},view:{meshes:[{positions,indices}],center:[0,0,0],radius:1},camera:{yaw:0,pitch:0,zoom:1,panX:0,panY:0}};const it=drawPreview(context as any,frame as any,true,(p:any)=>p);expect(it.next().done).toBe(false);it.return([]);expect(fills).toBe(0);expect(it.next().done).toBe(true);});

test("retained untextured section projection count",()=>{const positions=[[0,0,1],[1,0,1],[0,1,1]],indices=Array.from({length:1800},(_,i)=>i%3),noop=()=>{};let calls=0;const context={miterLimit:10,beginPath:noop,moveTo:noop,lineTo:noop,closePath:noop,fill:noop,stroke:noop},frame={pixelRatio:1,width:100,height:100,wireframe:false,selected:"",identify:()=>undefined,section:{axis:"z",side:"positive",offset:0},view:{meshes:[{positions,indices}],center:[0,0,0],radius:1},camera:{yaw:0,pitch:0,zoom:1,panX:0,panY:0}};const it=drawPreview(context as any,frame as any,true,(p:any)=>{calls++;return p});let r;do{r=it.next()}while(!r.done);expect(r.value).toHaveLength(600);expect(calls).toBe(process.env.IFC_SECTION_FAST_OVERLAY==="1"||process.env.IFC_SECTION_FAST_EXPECT_OPTIMIZED==="1"?3:1803);});
