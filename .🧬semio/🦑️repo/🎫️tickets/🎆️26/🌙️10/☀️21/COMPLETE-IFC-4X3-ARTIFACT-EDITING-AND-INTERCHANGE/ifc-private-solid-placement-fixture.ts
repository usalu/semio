/** 🧰 Authors an unshared IFC3D placement with both optional directions unset. */
import assert from "node:assert/strict";
import {makeImplicitPlanarBoundsFixture} from "./ifc-implicit-planar-bounds-fixture.ts";
export async function makePrivateSolidPlacementFixture(){
 const original=await makeImplicitPlanarBoundsFixture(),anchor="#1003=IFCLOCALPLACEMENT($,#45);";
 assert.equal(original.split(anchor).length,2);
 const source=original.replace(anchor,"#1003=IFCLOCALPLACEMENT($,#8000);");
 const end=source.lastIndexOf("ENDSEC;");
 return source.slice(0,end)+"#8000=IFCAXIS2PLACEMENT3D(#8001,$,$);\n#8001=IFCCARTESIANPOINT((12.,0.,0.));\n"+source.slice(end);
}
