import { test,expect,mock,afterAll } from "bun:test";
import { resolve,dirname } from "node:path";
import { pathToFileURL } from "node:url";
import { staged } from "./ktx2-batch-syntax.test.ts";
import { makeGlb } from "./ktx2-glb-real-fixture.test.ts";
import { prepared,parseWorldGlb,discardWorldGltfV1,acceptWorldGltfResultV1 } from "./ktx2-parser-staged.test.ts";
const find=(suffix:string)=>{const entry=Object.entries(staged).find(([path])=>path.endsWith(suffix));if(!entry)throw Error(suffix);return entry;};
const [glbPath,code]=find("🌐️World3dHost/🧩️glb-surface/🟦️.tsx"), [custodyPath,custody]=find("🌐️http-mesh-transfer/🧩️gltf/🫙️custody.ts");
const js=(source:string,loader:"ts"|"tsx")=>new Bun.Transpiler({loader}).transformSync(source);const data=(source:string)=>"data:text/javascript;base64,"+Buffer.from(source).toString("base64");const custodyUrl=data(js(custody,"ts"));
const parserPath=resolve(dirname(glbPath),"../🌐️http-mesh-transfer/🧩️gltf/🟦️.ts");mock.module(parserPath,()=>({parseWorldGlb,discardWorldGltfV1,acceptWorldGltfResultV1}));mock.module("@semio-tech/ui-react/gltf-preview",()=>prepared);
const rootDir=dirname(resolve(glbPath));let source=code.replace(/(from\s+["'])(\.[^"']+)(["'])/g,(_all,prefix,path,suffix)=>prefix+(resolve(rootDir,path)===resolve(custodyPath)?custodyUrl:pathToFileURL(resolve(rootDir,path)).href)+suffix);source += "\nexport { worldRendererEntry, worldRendererLoader, retainWorldRendererSource, worldGlbRoots };\n";
const originalFetch=globalThis.fetch;let requests=0;let input:Uint8Array;let mode:"basis"|"plain"="basis";const target="https://example.test/real-basis.glb";
globalThis.fetch=((address:any,init:any)=>String(address)===target?(requests++,Promise.resolve(new Response(mode === "basis" ? makeGlb(input) : JSON.stringify({asset:{version:"2.0"},scenes:[{nodes:[]}],scene:0}),{status:200,headers:{"content-type":mode === "basis" ? "model/gltf-binary" : "model/gltf+json"}}))):originalFetch(address,init)) as typeof fetch;
afterAll(()=>{globalThis.fetch=originalFetch;});
export const m=await import(data(js(source,"tsx")));
const fixture=await Bun.file(process.cwd()+"/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🧱️ktx2/🧪️tests/🧫️fixtures/ktx2.json").json();input=Uint8Array.from(Buffer.from(fixture.textures.find((x:any)=>x.name==="etc1s-one-texel").ktx2,"base64"));
const turn=()=>new Promise(resolve=>setTimeout(resolve,0));

test("preopen hands one source to the exact renderer and refetches only after eviction",async()=>{
 const url=target;requests=0;mode="basis";
 const renderer={domElement:new EventTarget(),getContext:()=>context},context={};const opening=m.openWorldGlbSource(url),releaseSource=m.retainWorldGlbSource(url),entry=m.worldRendererEntry(renderer),releaseRenderer=m.retainWorldRendererSource(entry,url);
 try {await opening.ready;expect(requests).toBe(1);const Loader=m.worldRendererLoader(entry);const loaded=await new Promise<any>((resolve,reject)=>new Loader().load(url,resolve,undefined,reject));expect(loaded.scene.children).toHaveLength(1);expect(requests).toBe(1);expect(m.worldGlbRoots.state(url)).toBe("evicted");
 releaseRenderer();await turn();const releaseNext=m.retainWorldRendererSource(entry,url);try{const next=await new Promise<any>((resolve,reject)=>new (m.worldRendererLoader(entry))().load(url,resolve,undefined,reject));expect(next).not.toBe(loaded);expect(requests).toBe(2);}finally{releaseNext();}
 }finally{releaseSource?.();opening.release();await turn();entry.guard.close();}
});

test("two Canvas renderers retire their real parsed textures independently",async()=>{
 const url=target;requests=0;mode="basis";const opening=m.openWorldGlbSource(url),releaseSource=m.retainWorldGlbSource(url);const contextA={},contextB={};const rendererA={domElement:new EventTarget(),getContext:()=>contextA},rendererB={domElement:new EventTarget(),getContext:()=>contextB};const a=m.worldRendererEntry(rendererA),b=m.worldRendererEntry(rendererB),releaseA=m.retainWorldRendererSource(a,url),releaseB=m.retainWorldRendererSource(b,url);
 try {await opening.ready;const load=(entry:any)=>new Promise<any>((resolve,reject)=>new (m.worldRendererLoader(entry))().load(url,resolve,undefined,reject));const [one,two]=await Promise.all([load(a),load(b)]);expect(requests).toBe(1);const texA=one.scene.children[0].material.map,texB=two.scene.children[0].material.map;let retiredA=0,retiredB=0;texA.addEventListener("dispose",()=>retiredA++);texB.addEventListener("dispose",()=>retiredB++);expect(texA).not.toBe(texB);releaseA();await turn();expect([retiredA,retiredB]).toEqual([1,0]);rendererB.domElement.dispatchEvent(new Event("webglcontextlost"));expect([retiredA,retiredB]).toEqual([1,1]);rendererB.domElement.dispatchEvent(new Event("webglcontextrestored"));expect(m.worldRendererLoader(b)).toBeDefined();
 }finally{releaseA();releaseB();releaseSource?.();opening.release();await turn();a.guard.close();b.guard.close();}
});

test("same URL refetch reclassifies a changed body without replacing an earlier renderer result",async()=>{
 const url=target;mode="basis";requests=0;const opening=m.openWorldGlbSource(url),releaseSource=m.retainWorldGlbSource(url),context={};const renderer={domElement:new EventTarget(),getContext:()=>context},entry=m.worldRendererEntry(renderer),releaseRenderer=m.retainWorldRendererSource(entry,url);
 try {await opening.ready;const basis=await new Promise<any>((resolve,reject)=>new (m.worldRendererLoader(entry))().load(url,resolve,undefined,reject));let disposed=0;basis.scene.children[0].material.map.addEventListener("dispose",()=>disposed++);expect(m.worldGlbRoots.state(url)).toBe("evicted");mode="plain";const fresh=await m.worldGlbRoots.load(url);expect(prepared.gltfNeedsRendererV1(fresh.body)).toBe(false);expect(requests).toBe(2);const plain=await new Promise<any>((resolve,reject)=>new m.MountedWorldGlbLoader().load(url,resolve,undefined,reject));expect(plain.scene.children).toHaveLength(0);expect(disposed).toBe(0);expect(m.worldGlbRoots.state(url)).toBe("evicted");
 }finally{releaseRenderer();releaseSource?.();opening.release();await turn();entry.guard.close();m.resetWorldGlbCache(url);mode="basis";}
});

test("repeated context restoration creates new loaders and refetches only retired source bodies",async()=>{
 const url=target;mode="basis";requests=0;const opening=m.openWorldGlbSource(url),releaseSource=m.retainWorldGlbSource(url),context={};const renderer={domElement:new EventTarget(),getContext:()=>context},entry=m.worldRendererEntry(renderer),releaseRenderer=m.retainWorldRendererSource(entry,url);
 try {await opening.ready;let previous:any;for(let i=0;i<3;i++){const Loader=m.worldRendererLoader(entry);if(previous)expect(Loader).not.toBe(previous);const result=await new Promise<any>((resolve,reject)=>new Loader().load(url,resolve,undefined,reject));let disposed=0;result.scene.children[0].material.map.addEventListener("dispose",()=>disposed++);renderer.domElement.dispatchEvent(new Event("webglcontextlost"));expect(disposed).toBe(1);renderer.domElement.dispatchEvent(new Event("webglcontextrestored"));previous=Loader;}expect(requests).toBe(3);
 }finally{releaseRenderer();releaseSource?.();opening.release();await turn();entry.guard.close();}
});

test("ordinary GLB preopen keeps the neutral parsed cache after the transient body is evicted",async()=>{
 const url=target;mode="plain";requests=0;const first=m.openWorldGlbSource(url);try{const result=await first.ready;expect(result).toBeDefined();expect(requests).toBe(1);expect(m.worldGlbRoots.state(url)).toBe("evicted");const second=m.openWorldGlbSource(url);try{await second.ready;expect(requests).toBe(1);}finally{second.release();}}finally{first.release();await turn();m.resetWorldGlbCache(url);mode="basis";}
});

test("a body changed after renderer selection is refused and retry reclassifies it",async()=>{
 const url=target;mode="basis";requests=0;const opening=m.openWorldGlbSource(url),releaseSource=m.retainWorldGlbSource(url),context={};const renderer={domElement:new EventTarget(),getContext:()=>context},entry=m.worldRendererEntry(renderer),releaseRenderer=m.retainWorldRendererSource(entry,url);
 try {await opening.ready;const lease=await m.worldGlbRoots.borrow(url,new AbortController().signal);expect(prepared.gltfNeedsRendererV1(lease.value.body)).toBe(true);lease.release();expect(m.worldGlbRoots.state(url)).toBe("evicted");mode="plain";await expect(new Promise((resolve,reject)=>new (m.worldRendererLoader(entry))().load(url,resolve,undefined,reject))).rejects.toThrow("Mesh source changed during renderer selection");m.resetWorldGlbCache(url);const fresh=await m.worldGlbRoots.load(url);expect(prepared.gltfNeedsRendererV1(fresh.body)).toBe(false);const result=await new Promise<any>((resolve,reject)=>new m.MountedWorldGlbLoader().load(url,resolve,undefined,reject));expect(result.scene.children).toHaveLength(0);expect(requests).toBe(3);
 }finally{releaseRenderer();releaseSource?.();opening.release();await turn();entry.guard.close();m.resetWorldGlbCache(url);mode="basis";}
});
