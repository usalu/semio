/** 🧪 Checks connected coplanar authored faces and their native certified volume. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {makeCoplanarSolidFixture} from "./ifc-coplanar-solid-fixture.ts";
import fixture from "./ifc-coplanar-solid-cases.json";

const dir=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry");
const {certifyIfcPlanarConvexSolid}=await import(pathToFileURL(resolve(dir,"planar-convex-solid.ts")).href);
type Point=[number,number,number];
const volume=([a,b,c]:Point,[d,e,f]:Point,[g,h,i]:Point)=>(a*(e*i-f*h)+b*(f*g-d*i)+c*(d*h-e*g))/6;

test("coplanar AdvancedFaces remain separate in the triangulated closed shell",async()=>{
 const result=await certifyIfcPlanarConvexSolid(await makeCoplanarSolidFixture(),BigInt(fixture.item));
 expect(result.vertices.length).toBe(fixture.vertices);
 expect(result.triangles.length).toBe(fixture.triangles);
 expect(result.triangleFaces.map(Number)).toEqual(fixture.faces);
 expect(result.triangles.reduce((sum:number,[a,b,c]:Point)=>sum+volume(result.vertices[a]!,result.vertices[b]!,result.vertices[c]!),0)).toBeCloseTo(fixture.volume);
});

test("coplanar split refuses a point outside the intended face",async()=>{
 await expect(certifyIfcPlanarConvexSolid(await makeCoplanarSolidFixture(fixture.outside),BigInt(fixture.item))).rejects.toThrow("ifc.brep.planar-convex.");
});

test("coplanar mesh certification is cancellable before publishing a result",async()=>{
 const controller=new AbortController(),reason=Error("validation cancelled");
 const source=await makeCoplanarSolidFixture();
 await expect(certifyIfcPlanarConvexSolid(source,BigInt(fixture.item),{signal:controller.signal,progress:(value:{phase:string})=>{
  if(value.phase==="certified-coplanar-solid")controller.abort(reason);
 }})).rejects.toBe(reason);
});
