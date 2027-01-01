/** 🧪 Verifies a genus-one IFC manifold whose faces each own just one outer loop. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {makeSplitCapTunnelFixture} from "./ifc-split-cap-tunnel-fixture.ts";
import vectors from "./ifc-split-cap-tunnel-cases.json";

const dir=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry");
const {certifyIfcPreviewSolid}=await import(pathToFileURL(resolve(dir,"closed-solid-preview.ts")).href);
type Point=[number,number,number];
const volume=([a,b,c]:Point,[d,e,f]:Point,[g,h,i]:Point)=>(a*(e*i-f*h)+b*(f*g-d*i)+c*(d*h-e*g))/6;

test("one connected single-loop face network retains its authored genus-one tunnel",async()=>{
 const actual=await certifyIfcPreviewSolid(await makeSplitCapTunnelFixture(),BigInt(vectors.item),{});
 expect(actual.faces.length).toBe(vectors.faces);
 expect(actual.vertices.length).toBe(vectors.vertices);
 expect(actual.triangles.length).toBe(vectors.triangles);
 expect(actual.vertices.length-actual.edges+actual.faces.length).toBe(0);
 expect(actual.triangles.reduce((sum:number,[a,b,c]:Point)=>sum+volume(actual.vertices[a]!,actual.vertices[b]!,actual.vertices[c]!),0)).toBeCloseTo(vectors.volume);
});

test("a tunnel missing one authored cap sector is refused",async()=>{
 await expect(certifyIfcPreviewSolid(await makeSplitCapTunnelFixture(true),BigInt(vectors.item),{})).rejects.toThrow("ifc.brep.planar-convex.open-shell");
});
