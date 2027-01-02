import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {JSDOM} from "jsdom";
import * as T from "three";
const root=JSON.parse(readFileSync(new URL("./🗑️generated/bim-candidate-source-1625.json",import.meta.url),"utf8")).root,path="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧱️instance-layers/🧩️instance-batch-layer/🟦️.tsx",source=readFileSync(join(root,path),"utf8");
test("a removed batch instance cannot be picked as a different element",async()=>{
 const dom=new JSDOM("<!doctype html><div id='root'></div>",{url:"http://localhost/"}),prior=Object.getOwnPropertyDescriptors(globalThis);
 for(const [k,v] of Object.entries({window:dom.window,document:dom.window.document,navigator:dom.window.navigator,IS_REACT_ACT_ENVIRONMENT:true}))Object.defineProperty(globalThis,k,{value:v,configurable:true,writable:true});
 const React=await import("react"),{createRoot}=await import("react-dom/client"),geo=new T.BoxGeometry(2,2,2),mesh=new T.InstancedMesh(geo,new T.MeshBasicMaterial(),3),seen:string[]=[];
 const a=source.indexOf("  const cursorRef = useRef(0);"),b=source.indexOf("  const paintRef =",a),c=source.indexOf("  const hit = (slot:",b),d=source.indexOf("  const faceId =",c),e=source.indexOf("        onClick={(event:",d),f=source.indexOf("\n        onPointerMove=",e);
 expect([a,b,c,d,e,f].every(x=>x>=0)).toBe(true);
 const click=source.slice(e,f).replace(/^\s*onClick=\{/,"const click = ").replace(/\}\}\s*$/,"};");
 const pieces=source.slice(a,b)+source.slice(c,d)+click;
 const code=new Bun.Transpiler({loader:"ts"}).transformSync(pieces),env={useRef:React.useRef,useLayoutEffect:React.useLayoutEffect,mesh,selectedSlotsRef:{current:new Set()},haloStaleRef:{current:false},writeHaloRef:{current:()=>{}},invalidate:()=>{},lines:null,outlined:0,source:null,targets:{face:false,mesh:true},meshData:{},pickEnabled:true,world3dFaceHandles:()=>true,onInstancePointerDown:(id:string)=>seen.push(id),onWorldPick:()=>{},faceId:()=>undefined,mergeMode:()=>""};
 const names=Object.keys(env);let api:any;const C=new Function("React","env","capture","return function C(props){const {"+names.join(",")+"}=env;const {batch,instances}=props;"+code+";React.useLayoutEffect(()=>capture({click,hit}),[batch,instances]);return null}")(React,env,(x:any)=>{api=x}),app=createRoot(dom.window.document.getElementById("root")!);
 const items=[{id:"A"},{id:"B"},{id:"C"}];let batch={indexes:[0,1,2],disabled:false};
 try{
  mesh.count=0;await React.act(async()=>app.render(React.createElement(C,{batch,instances:items})));
  for(let i=0;i<3;i++)mesh.setMatrixAt(i,new T.Matrix4().makeTranslation(i*10,0,0));mesh.count=3;mesh.updateMatrixWorld(true);
  batch={indexes:[0,2],disabled:false};await React.act(async()=>app.render(React.createElement(C,{batch,instances:items})));
  const ray=new T.Raycaster(new T.Vector3(10,0,10),new T.Vector3(0,0,-1)),hits=ray.intersectObject(mesh);expect(hits[0]?.instanceId).toBe(1);
  if(hits[0])api.click({instanceId:hits[0].instanceId,faceIndex:0,shiftKey:false,ctrlKey:false,metaKey:false,stopPropagation(){}});
  expect(seen).toEqual([]);
 }finally{await React.act(async()=>app.unmount());geo.dispose();mesh.dispose();dom.window.close();for(const k of ["window","document","navigator","IS_REACT_ACT_ENVIRONMENT"]){const d=prior[k];if(d)Object.defineProperty(globalThis,k,d);else Reflect.deleteProperty(globalThis,k)}}
});
