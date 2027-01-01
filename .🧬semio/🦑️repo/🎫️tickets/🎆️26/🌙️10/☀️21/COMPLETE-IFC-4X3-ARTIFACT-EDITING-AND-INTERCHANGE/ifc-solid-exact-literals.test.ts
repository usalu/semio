/** 🧪 Differentiates exact authored numeric tokens from indistinguishable binary floats. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {makePlanarConvexFixture} from "./ifc-planar-convex-solid-fixture.ts";

const geometry=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry");
const {certifyIfcPreviewSolid}=await import(pathToFileURL(resolve(geometry,"closed-solid-preview.ts")).href);

test("equivalent exponent and source trivia preserve the exact authored mesh",async()=>{
 const source=await makePlanarConvexFixture();
 const anchor="#2701=IFCCARTESIANPOINT((4.,0.,0.));";
 expect(source.split(anchor)).toHaveLength(2);
 const current=source.replace(anchor,"#2701=IFCCARTESIANPOINT(( /* exact coordinate */ +4.000E+0 , 0 , 0. ));");
 const original=await certifyIfcPreviewSolid(source,2600n,{});
 expect(await certifyIfcPreviewSolid(current,2600n,{})).toEqual(original);
});

test("a real token rounded by Number still fails declared exact edge and plane consistency",async()=>{
 const source=await makePlanarConvexFixture();
 const anchor="#2701=IFCCARTESIANPOINT((4.,0.,0.));";
 expect(source.split(anchor)).toHaveLength(2);
 const drift="4.0000000000000001";
 expect(Number(drift)).toBe(4);
 const current=source.replace(anchor,"#2701=IFCCARTESIANPOINT(("+drift+",0.,0.));");
 await expect(certifyIfcPreviewSolid(current,2600n,{})).rejects.toThrow("ifc.brep.planar-convex.unbound-plane");
});
