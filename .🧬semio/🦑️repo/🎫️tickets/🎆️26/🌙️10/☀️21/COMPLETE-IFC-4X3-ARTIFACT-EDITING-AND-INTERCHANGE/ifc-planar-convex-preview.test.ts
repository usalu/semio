/** 🧪 Verifies the same oblique native solid in both candidate preview owners. */
import {expect,test} from "bun:test";
import {plugin} from "bun";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {makePlanarConvexFixture} from "./ifc-planar-convex-solid-fixture.ts";
import {planarConvexPreview} from "./ifc-planar-convex-preview.ts";

const {updates}=await planarConvexPreview(),io=resolve(dirname(appPath),"../🚪️io");
const geometry=resolve(io,"geometry"),selected=new Map([...updates].filter(([path])=>dirname(path)===geometry));
plugin({name:"planar-convex-preview-test",setup(builder){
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
const extent=(points:number[][])=>[0,1,2].map(axis=>{
 const values=points.map(point=>point[axis]!);
 return Math.max(...values)-Math.min(...values);
});

test("mapped occurrence and type preview admit the same source shell and its declared length units",async()=>{
 const source=await makePlanarConvexFixture();
 const world=await readIfcAuthoredSolidWorld(source,1001n,options);
 expect([world.item,world.product,world.shell,world.faceCount]).toEqual([2600n,1001n,2601n,4]);
 expect(world.triangles).toHaveLength(4);
 const snapshot=await parseIfc4x3Step(source),baseline=await previewIfc4x3Type(snapshot,43n);
 const projected=await addCertifiedIfcTypeSolids(snapshot,43n,source,baseline);
 const mesh=projected.artifact?.[0];
 expect([mesh?.entityId,mesh?.typeId,mesh?.mapId]).toEqual([2600n,43n,44n]);
 expect(mesh?.indices).toHaveLength(12);
 for(const [index,value] of extent(mesh!.positions).entries())expect(value).toBeCloseTo([4,6,8][index]!*.0254,12);
 const worldExtents=extent(world.positions.map(vertex=>[...vertex])).sort((a,b)=>a-b);
 for(const [index,value] of worldExtents.entries())expect(value).toBeCloseTo([4,6,8][index]!*.0254,12);
});

test("an inward authored face remains unavailable in both preview entry points",async()=>{
 const original=await makePlanarConvexFixture();
 const changed=original.replace("#2862=IFCADVANCEDFACE((#2857),#2861,.T.);","#2862=IFCADVANCEDFACE((#2857),#2861,.F.);");
 expect(changed).not.toBe(original);
 await expect(readIfcAuthoredSolidWorld(changed,1001n,options)).rejects.toThrow("ifc.brep.planar-convex.face-winding");
 const snapshot=await parseIfc4x3Step(changed),baseline=await previewIfc4x3Type(snapshot,43n);
 expect(await addCertifiedIfcTypeSolids(snapshot,43n,changed,baseline)).toBe(baseline);
});
