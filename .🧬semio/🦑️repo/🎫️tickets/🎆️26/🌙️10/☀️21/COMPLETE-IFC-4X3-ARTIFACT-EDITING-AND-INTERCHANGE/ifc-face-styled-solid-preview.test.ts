/** 🧪 Verifies authored face ownership across native type and reflected occurrence meshes. */
import {expect,test} from "bun:test";
import {plugin} from "bun";
import {createRequire} from "node:module";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {readCapturedSolidSources} from "./ifc-r386-captured-sources.ts";
import {makeFaceStyledFixture} from "./ifc-face-styled-solid-fixture.ts";
import vector from "./ifc-face-styled-solid-cases.json";

const {updates}=await readCapturedSolidSources("r386"),io=resolve(dirname(appPath),"../🚪️io"),geometry=resolve(io,"geometry");
const selected=new Map([...updates].filter(([path])=>dirname(path)===geometry));
plugin({name:"face-styled-solid-test",setup(builder){
 builder.onResolve({filter:/(^|\/)(?:authored-solid-world|certified-type-solid|certified-placed-preview|certified-solid-appearance|closed-solid-preview|planar-convex-solid|authored-closed-solid)[.]ts$/u},({path,importer})=>{
  const target=resolve(importer?dirname(importer):process.cwd(),path);
  if(selected.has(target))return {path:target};
 });
 for(const [path,contents] of selected)
  builder.onLoad({filter:new RegExp("^"+path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$")},()=>({contents,loader:"ts",resolveDir:dirname(path)}));
}});
const {addProvedAdvancedSolids}=await import(pathToFileURL(resolve(geometry,"certified-placed-preview.ts")).href);
const {addCertifiedIfcTypeSolids}=await import(pathToFileURL(resolve(geometry,"certified-type-solid.ts")).href);
const {parseIfc4x3Step}=await import(pathToFileURL(resolve(io,"step.ts")).href);
const {extractIfc4x3Triangles}=await import(pathToFileURL(resolve(io,"geometry.ts")).href);
const {previewIfc4x3Type}=await import(pathToFileURL(resolve(io,"type-preview.ts")).href);
const model=BigInt(vector.product),type=BigInt(vector.type);
const expected=vector.triangleFaces.map(id=>vector.colors[vector.faceIds.indexOf(id)]!);

async function outcomes(source:string){
 const snapshot=await parseIfc4x3Step(source),options={signal:new AbortController().signal};
 const placed=await addProvedAdvancedSolids(snapshot,await extractIfc4x3Triangles(snapshot),options,{read:async()=>source});
 const typed=await addCertifiedIfcTypeSolids(snapshot,type,source,await previewIfc4x3Type(snapshot,type),options);
 return {placed,typed,current:placed.artifact?.find((row:{productId:bigint})=>row.productId===model),typeMesh:typed.artifact?.[0]};
}

test("all four colors follow their native faces through subdivision and reflected occurrence winding",async()=>{
 const actual=await outcomes(await makeFaceStyledFixture());
 expect(actual.current?.faceRgba).toEqual(expected);
 expect(actual.typeMesh?.faceRgba).toEqual(expected);
 expect(actual.current?.indices).toHaveLength(18);
 expect(actual.typeMesh?.indices).toHaveLength(18);
 expect(actual.current?.rgba).toBeUndefined();
 expect(actual.placed.diagnostics.some((issue:{code:string})=>issue.code==="geometry.unsupported-item")).toBe(false);
});
test("an incomplete or ambiguous face appearance remains explicit",async()=>{
 for(const mode of ["missing","ambiguous","base"] as const){
  const actual=await outcomes(await makeFaceStyledFixture(mode));
  expect(actual.current).toBeUndefined();
  expect(actual.typeMesh?.faceRgba).toBeUndefined();
  expect(actual.typed.diagnostics.some((issue:{code:string})=>issue.code==="geometry.type-style-unsupported")).toBe(true);
 }
});
test("WebIFC independently reads the native StyledItem, face and opacity associations",async()=>{
 const dir=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof"),web=createRequire(resolve(dir,"package.json"))(resolve(dir,"web-ifc-api-node.js"));
 expect((await Bun.file(resolve(dir,"package.json")).json()).version).toBe("0.0.81");
 const api=new web.IfcAPI();
 await api.Init();
 const handle=api.OpenModel(new TextEncoder().encode(await makeFaceStyledFixture()));
 try{
  for(const [index,face] of vector.faceIds.entries()){
   const styled=api.GetLine(handle,4203+index*4),style=api.GetLine(handle,styled.Styles[0].value);
   const shading=api.GetLine(handle,style.Styles[0].value),rgb=api.GetLine(handle,shading.SurfaceColour.value);
   expect(styled.Item.value).toBe(face);
   expect([rgb.Red.value,rgb.Green.value,rgb.Blue.value,1-shading.Transparency.value]).toEqual(vector.colors[index]!);
  }
 }finally{api.CloseModel(handle);api.Dispose();}
});
