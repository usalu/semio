/** 🧪 Proves unmarked native plane bounds from exact signed source winding. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {makeImplicitPlanarBoundsFixture} from "./ifc-implicit-planar-bounds-fixture.ts";
import {makeInnerBoundShellFixture} from "./ifc-inner-bound-shell-fixture.ts";
import {makePlanarConvexFixture} from "./ifc-planar-convex-solid-fixture.ts";
import vectors from "./ifc-inner-bound-shell-cases.json";

const dir=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry");
const {certifyIfcPreviewSolid}=await import(pathToFileURL(resolve(dir,"closed-solid-preview.ts")).href);
const {certifyIfcPlanarConvexSolid}=await import(pathToFileURL(resolve(dir,"planar-convex-solid.ts")).href);

test("unmarked and unordered IFC loops retain the exact authored hole mesh",async()=>{
 const actual=await certifyIfcPreviewSolid(await makeImplicitPlanarBoundsFixture(),BigInt(vectors.item),{});
 const marked=await certifyIfcPreviewSolid(await makeInnerBoundShellFixture(),BigInt(vectors.item),{});
 const keys=(proof:typeof actual)=>proof.triangles.map((triangle:[number,number,number])=>triangle.map(id=>proof.vertices[id].join(",")).toSorted().join("/")).toSorted();
 expect(keys(actual)).toEqual(keys(marked));
 expect(actual.triangles.length).toBe(vectors.triangles);
});

test("a single unmarked convex face bound resolves directly",async()=>{
 const source=await makePlanarConvexFixture();
 const actual=await certifyIfcPlanarConvexSolid(source.replaceAll("IFCFACEOUTERBOUND(","IFCFACEBOUND("),BigInt(vectors.item));
 const original=await certifyIfcPlanarConvexSolid(source,BigInt(vectors.item));
 expect(actual).toEqual(original);
});

test("multiple positively oriented unmarked loops are refused",async()=>{
 await expect(certifyIfcPreviewSolid(await makeImplicitPlanarBoundsFixture(true),BigInt(vectors.item),{})).rejects.toThrow("ifc.brep.planar-convex.face-bound");
});

test("an unmarked inner loop outside the outer loop is refused",async()=>{
 await expect(certifyIfcPreviewSolid(await makeImplicitPlanarBoundsFixture(false,true),BigInt(vectors.item),{})).rejects.toThrow("ifc.brep.planar-convex.face-hole-trim");
});
