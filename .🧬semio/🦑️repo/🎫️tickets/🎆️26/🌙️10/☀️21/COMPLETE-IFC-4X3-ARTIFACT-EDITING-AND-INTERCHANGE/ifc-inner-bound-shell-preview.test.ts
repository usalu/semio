/** 🧪 Verifies a true native inner boundary through a closed IFC shell. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {makeInnerBoundShellFixture} from "./ifc-inner-bound-shell-fixture.ts";
import fixture from "./ifc-inner-bound-shell-cases.json";

const dir=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry");
const {certifyIfcPreviewSolid}=await import(pathToFileURL(resolve(dir,"closed-solid-preview.ts")).href);
type Point=[number,number,number];
const volume=([a,b,c]:Point,[d,e,f]:Point,[g,h,i]:Point)=>(a*(e*i-f*h)+b*(f*g-d*i)+c*(d*h-e*g))/6;

test("the native shell keeps both authored inner bounds and the through-hole volume",async()=>{
 const actual=await certifyIfcPreviewSolid(await makeInnerBoundShellFixture(),BigInt(fixture.item),{});
 expect(actual.faces.length).toBe(fixture.faces.length);
 expect(actual.vertices.length).toBe(fixture.points.length);
 expect(actual.triangles.length).toBe(fixture.triangles);
 expect(actual.triangles.reduce((sum:number,[a,b,c]:Point)=>sum+volume(actual.vertices[a]!,actual.vertices[b]!,actual.vertices[c]!),0)).toBeCloseTo(fixture.volume);
});

test("an authored inner loop that claims the outer winding is refused",async()=>{
 await expect(certifyIfcPreviewSolid(await makeInnerBoundShellFixture(true),BigInt(fixture.item),{})).rejects.toThrow("ifc.brep.planar-convex.inner-winding");
});

test("an inner bound outside the source outer loop is refused",async()=>{
 await expect(certifyIfcPreviewSolid(await makeInnerBoundShellFixture(false,true),BigInt(fixture.item),{})).rejects.toThrow("ifc.brep.planar-convex.face-hole-trim");
});
