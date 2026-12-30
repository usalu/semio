import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Box3,Vector3} from "three";
import schema from "./ifc-grid-visibility.schema.json";
import cases from "./ifc-grid-visibility-cases.json";
import {source} from "./ifc-grid-visibility-overlay.ts";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
const path=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts");
const app=source(readFileSync(path,"utf8")),start=app.indexOf("async function applyModelVisibility("),end=app.indexOf("function changeVisibility(",start);if(start<0||end<0)throw Error("visibility extraction");
const js=new Bun.Transpiler({loader:"ts"}).transformSync(app.slice(start,end));
const build=(checkpoint:Function)=>new Function("ifcCheckpoint",js+";return applyModelVisibility;")(checkpoint);
test("schema vectors and Three.js bounds preserve current grid ownership",async()=>{
expect(new Ajv().validate(schema,cases)).toBe(true);const meshes=[{productId:16n,positions:new Float32Array([0,0,0,1,1,1]),indices:new Uint32Array([0,1,1])},{productId:17n,positions:new Float32Array([3,3,3,4,4,4]),indices:new Uint32Array([0,1,1])}];const bounds=new Map(meshes.map(mesh=>{const box=new Box3().setFromPoints([new Vector3(...mesh.positions.slice(0,3) as [number,number,number]),new Vector3(...mesh.positions.slice(3,6) as [number,number,number])]);return [mesh,{min:box.min.toArray(),max:box.max.toArray()}]}));const view={meshes,meshBounds:bounds,bounds:{min:[0,0,0],max:[4,4,4]},work:14},products=new Map([["16",meshes[0]],["17",meshes[1]]]),apply=build(async(control:any)=>control.signal.throwIfAborted());
for(const c of cases){const entities=new Map(c.gridExists?[["283",{typeName:"IFCGRID"}]]:[]),result=await apply(view,products,entities,new Set(c.requested),{signal:new AbortController().signal});expect([...(result?.hidden??[])]).toEqual(c.expectedHidden);expect((result?.view??view).meshes.map((m:any)=>String(m.productId))).toEqual(c.visibleMeshes);if(result?.view.meshes.length===1)expect(result.view.bounds).toEqual(bounds.get(meshes[1]!));}
const stop=new AbortController();stop.abort();await expect(apply(view,products,new Map([["283",{typeName:"IFCGRID"}]]),new Set(["283"]),{signal:stop.signal})).rejects.toThrow();
});
