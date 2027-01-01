/** 🧰 Authors bounded planar faces with the schema's optional outer marker absent. */
import assert from "node:assert/strict";
import {makeInnerBoundShellFixture} from "./ifc-inner-bound-shell-fixture.ts";

export async function makeImplicitPlanarBoundsFixture(reverseHole=false,displacedHole=false){
 let source=(await makeInnerBoundShellFixture(reverseHole,displacedHole)).replaceAll("IFCFACEOUTERBOUND(","IFCFACEBOUND(");
 const anchor="IFCADVANCEDFACE((#7405,#7411),";
 assert.equal(source.split(anchor).length,2);
 source=source.replace(anchor,"IFCADVANCEDFACE((#7411,#7405),");
 return source;
}
