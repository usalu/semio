/** 🧪 Verifies the two native faces share the authored polyline bend without seams. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {makeBentPlanarEdgeFixture} from "./ifc-bent-planar-edge-fixture.ts";
import fixture from "./ifc-bent-planar-edge-cases.json";

const dir=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry");
const {certifyIfcPreviewSolid}=await import(pathToFileURL(resolve(dir,"closed-solid-preview.ts")).href);
type Point=[number,number,number];
const volume=([a,b,c]:Point,[d,e,f]:Point,[g,h,i]:Point)=>(a*(e*i-f*h)+b*(f*g-d*i)+c*(d*h-e*g))/6;
async function prove(elbow:readonly number[]=fixture.elbow,reversed=false){
 return certifyIfcPreviewSolid(await makeBentPlanarEdgeFixture(elbow,reversed),BigInt(fixture.item),{});
}

test("adjacent planar AdvancedFaces preserve both directions of the bent source edge",async()=>{
 const actual=await prove();
 expect(actual.vertices.length).toBe(fixture.vertices);
 expect(actual.triangles.length).toBe(fixture.triangles);
 const key=(point:readonly number[])=>point.join(",");
 const indices=[fixture.first,fixture.elbow,fixture.last].map(point=>actual.vertices.findIndex((value:Point)=>key(value)===key(point)));
 expect(indices.every(index=>index>=0)).toBe(true);
 for(const [a,b] of [[indices[0],indices[1]],[indices[1],indices[2]]]){
  const directions=actual.triangles.flatMap((triangle:Point)=>triangle.flatMap((from,i)=>{
   const to=triangle[(i+1)%3];
   return from===a&&to===b?[1]:from===b&&to===a?[-1]:[];
  }));
  expect(directions.toSorted()).toEqual([-1,1]);
 }
 expect(actual.triangles.reduce((sum:number,[a,b,c]:Point)=>sum+volume(actual.vertices[a]!,actual.vertices[b]!,actual.vertices[c]!),0)).toBeCloseTo(fixture.volume);
 expect(await prove(fixture.elbow,true)).toEqual(actual);
});

test("a bent shared edge must belong to both declared support planes",async()=>{
 await expect(prove(fixture.offPlane)).rejects.toThrow("ifc.brep.planar-convex.unbound-plane");
});

test("a bent shared edge outside the enclosing boundary is refused",async()=>{
 await expect(prove(fixture.outside)).rejects.toThrow("ifc.brep.planar-convex.");
});
