/** 🧪 Verifies that concave authored face loops preserve the cap, notch and volume. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {makeConcaveFaceShellFixture,makeCrossedCapFixture,makeObliqueConcaveFaceShellFixture} from "./ifc-concave-face-shell-fixture.ts";
import fixture from "./ifc-concave-face-shell-cases.json";

const dir=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry");
const {certifyIfcPreviewSolid}=await import(pathToFileURL(resolve(dir,"closed-solid-preview.ts")).href);
type Point=[number,number,number];
const volume=([a,b,c]:Point,[d,e,f]:Point,[g,h,i]:Point)=>(a*(e*i-f*h)+b*(f*g-d*i)+c*(d*h-e*g))/6;

test("one concave authored face per cap keeps the native L-shell topology and volume",async()=>{
 const actual=await certifyIfcPreviewSolid(await makeConcaveFaceShellFixture(),BigInt(fixture.item),{});
 expect(actual.faces.length).toBe(fixture.faces);
 expect(actual.vertices.length).toBe(fixture.vertices);
 expect(actual.triangles.length).toBe(fixture.triangles);
 expect(actual.triangleFaces.map(Number).filter((face:number)=>face===6702||face===6705).length).toBe(fixture.capTriangles);
 expect(actual.triangles.reduce((sum:number,[a,b,c]:Point)=>sum+volume(actual.vertices[a]!,actual.vertices[b]!,actual.vertices[c]!),0)).toBeCloseTo(fixture.volume);
});

test("a positive-area cap with crossing nonadjacent edges is refused before mesh admission",async()=>{
 await expect(certifyIfcPreviewSolid(await makeCrossedCapFixture(),BigInt(fixture.item),{})).rejects.toThrow("ifc.brep.planar-convex.face-trim");
});

test("the triangulated caps remain correct in oblique source planes",async()=>{
 const actual=await certifyIfcPreviewSolid(await makeObliqueConcaveFaceShellFixture(),BigInt(fixture.item),{});
 expect(actual.faces.length).toBe(fixture.faces);
 expect(actual.triangles.length).toBe(fixture.triangles);
 expect(actual.triangles.reduce((sum:number,[a,b,c]:Point)=>sum+volume(actual.vertices[a]!,actual.vertices[b]!,actual.vertices[c]!),0)).toBeCloseTo(fixture.volume);
});
