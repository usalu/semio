/** 🧪 Compares certified IFC body appearance with the independent native reader. */
import {expect,test} from "bun:test";
import {plugin} from "bun";
import {createRequire} from "node:module";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {styledSolidPreview} from "./ifc-styled-solid-preview.ts";
import {makeStyledSolidFixture} from "./ifc-styled-solid-fixture.ts";
import vectors from "./ifc-styled-solid-preview.json";

const {updates}=await styledSolidPreview(),io=resolve(dirname(appPath),"../🚪️io"),geometry=resolve(io,"geometry");
const selected=new Map([...updates].filter(([path])=>dirname(path)===geometry));
plugin({name:"styled-certified-ifc-test",setup(builder){
 const local=/(^|\/)(authored-solid-world|certified-type-solid|closed-solid-preview|planar-convex-solid|authored-closed-solid)[.]ts$/u;
 builder.onResolve({filter:local},({path,importer})=>{
  const target=resolve(importer?dirname(importer):process.cwd(),path);
  if(selected.has(target))return {path:target};
 });
 for(const [path,contents] of selected){
  const filter=new RegExp("^"+path.replace(/[.*+?^$(){}|[\]\\]/g,"\\$&")+"$");
  builder.onLoad({filter},()=>({contents,loader:"ts",resolveDir:dirname(path)}));
 }
}});
const {readIfcAuthoredSolidWorld}=await import(pathToFileURL(resolve(geometry,"authored-solid-world.ts")).href);
const {addCertifiedIfcTypeSolids}=await import(pathToFileURL(resolve(geometry,"certified-type-solid.ts")).href);
const {parseIfc4x3Step}=await import(pathToFileURL(resolve(io,"step.ts")).href);
const {previewIfc4x3Type}=await import(pathToFileURL(resolve(io,"type-preview.ts")).href);
const options={signal:new AbortController().signal,current:()=>{}};
async function previewType(source:string){
 const snapshot=await parseIfc4x3Step(source);
 return addCertifiedIfcTypeSolids(snapshot,43n,source,await previewIfc4x3Type(snapshot,43n));
}

test("both certified viewers keep the native RGB and opacity for the exact body",async()=>{
 const source=await makeStyledSolidFixture(),expected=vectors.style.expectedRgba;
 const placed=await readIfcAuthoredSolidWorld(source,1001n,options);
 expect(placed.rgba).toEqual(expected);
 expect(placed.representationItem).toBe(2007n);
 expect(placed.triangles).toHaveLength(4);
 const type=await previewType(source);
 expect(type.artifact?.[0]?.rgba).toEqual(expected);
 expect(type.artifact?.[0]?.indices).toHaveLength(12);

 const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");
 expect((await Bun.file(resolve(pkg,"package.json")).json()).version).toBe("0.0.81");
 const web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js")),api=new web.IfcAPI();
 await api.Init();
 const model=api.OpenModel(new TextEncoder().encode(source));
 try{
  const colors:number[][]=[];
  api.StreamMeshes(model,[1001],(mesh:{geometries:{size():number;get(index:number):{color:{x:number;y:number;z:number;w:number}}}})=>{
   for(let i=0;i<mesh.geometries.size();i++){
    const {x,y,z,w}=mesh.geometries.get(i).color;
    colors.push([x,y,z,w]);
   }
  });
  expect(colors).toEqual([expected]);
 }finally{api.CloseModel(model);api.Dispose();}
});

test("one-sided and conflicting styles cannot cross the exclusive color boundary",async()=>{
 for(const mode of ["conflicting-direct-style","one-sided-style"] as const){
  const source=await makeStyledSolidFixture(mode);
  await expect(readIfcAuthoredSolidWorld(source,1001n,options)).rejects.toThrow("ifc.brep.cap-style");
  const type=await previewType(source);
  expect(type.artifact?.[0]?.rgba).toBeUndefined();
  expect(type.diagnostics.some((entry:{code:string})=>entry.code==="geometry.type-style-unsupported")).toBe(true);
 }
});
