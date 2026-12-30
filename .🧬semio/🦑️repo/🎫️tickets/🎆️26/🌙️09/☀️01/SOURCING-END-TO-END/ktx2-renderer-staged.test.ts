import { expect,test } from "bun:test";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { Group,Mesh,BufferGeometry,MeshStandardMaterial } from "three";
const batch=await Bun.file(import.meta.dir+"/ktx2-world-batch.py").text();
const take=(prefix:string,end:string)=>{const a=batch.indexOf(prefix)+prefix.length,b=batch.indexOf(end,a);if(a<prefix.length||b<0)throw Error("missing staged block");return batch.slice(a,b);};
const custody=take("custody=r'''","'''\nput(root/");const scope=take("scope=r'''","/** 🧷️ Retains both the source");
const compile=async(code:string)=>import("data:text/javascript;base64,"+Buffer.from(new Bun.Transpiler({loader:"ts"}).transformSync(code)).toString("base64"));
const {createWorldRendererScopeV1}=await compile(custody);
let jobs:{renderer:any,resolve:(x:any)=>void}[]=[];const cleared:string[]=[];const retired:any[]=[];
const testkit={GLTFLoader,createWorldRendererScopeV1,worldGlbRoots:{has:()=>true,demand:()=>()=>{}},startWorldGlbAsset:(_url:string,_signal:AbortSignal,renderer:any)=>new Promise(resolve=>jobs.push({renderer,resolve})),discardWorldGltfV1:(result:any)=>{retired.push(result);result.scene.traverse((node:any)=>{node.geometry?.dispose();node.material?.dispose();});},useLoader:{clear:(_class:any,url:string)=>cleared.push(url)},parseByteFileUrl:()=>null,pageByteFileSources:{},worldGlbDeliveryUrl:(url:string)=>url};
(globalThis as any).__worldScopeTest=testkit;
const prelude="const {GLTFLoader,createWorldRendererScopeV1,worldGlbRoots,startWorldGlbAsset,discardWorldGltfV1,useLoader,parseByteFileUrl,pageByteFileSources,worldGlbDeliveryUrl} = globalThis.__worldScopeTest;\nconst scopedWorldRetirements=new Map();\n";
const m=await compile(prelude+scope+"\nexport {worldRendererEntry,worldRendererLoader,retainWorldRendererSource};");
const scene=()=>{const geometry=new BufferGeometry(),material=new MeshStandardMaterial(),root=new Group();let disposed=0;geometry.addEventListener("dispose",()=>disposed++);root.add(new Mesh(geometry,material));return {result:{scene:root,scenes:[root]},disposed:()=>disposed};};
const turn=()=>new Promise(resolve=>setTimeout(resolve,0));
const renderer=()=>({domElement:new EventTarget(),getContext:()=>context});const context={};

test("same source keeps decoded scenes and retirement per renderer",async()=>{
 jobs=[];retired.length=0;cleared.length=0;const url="https://example.test/a.glb",ra=renderer(),rb=renderer();const a=m.worldRendererEntry(ra),b=m.worldRendererEntry(rb),releaseA=m.retainWorldRendererSource(a,url),releaseB=m.retainWorldRendererSource(b,url);const A=m.worldRendererLoader(a),B=m.worldRendererLoader(b);expect(A).not.toBe(B);
 let gotA:any,gotB:any;new A().load(url,(v:any)=>gotA=v);new B().load(url,(v:any)=>gotB=v);await turn();expect(jobs).toHaveLength(2);const one=scene(),two=scene();jobs[0]!.resolve(one.result);jobs[1]!.resolve(two.result);await turn();expect(gotA).toBe(one.result);expect(gotB).toBe(two.result);releaseA();await turn();expect(one.disposed()).toBe(1);expect(two.disposed()).toBe(0);releaseB();await turn();expect(two.disposed()).toBe(1);expect(retired).toHaveLength(2);a.guard.close();b.guard.close();
});

test("lost context refuses a late parse and restoration creates a distinct loader",async()=>{
 jobs=[];const url="https://example.test/b.glb",r=renderer(),entry=m.worldRendererEntry(r),release=m.retainWorldRendererSource(entry,url),Old=m.worldRendererLoader(entry);let result="pending";new Old().load(url,()=>result="loaded",undefined,()=>result="cancelled");await turn();const late=scene();r.domElement.dispatchEvent(new Event("webglcontextlost"));jobs[0]!.resolve(late.result);await turn();expect(result).toBe("cancelled");expect(late.disposed()).toBe(1);r.domElement.dispatchEvent(new Event("webglcontextrestored"));expect(m.worldRendererLoader(entry)).not.toBe(Old);release();await turn();entry.guard.close();
});
