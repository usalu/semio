/** 🧰 Introduces one shared authored bend between two coplanar AdvancedFaces. */
import assert from "node:assert/strict";
import {makeCoplanarSolidFixture} from "./ifc-coplanar-solid-fixture.ts";
import fixture from "./ifc-bent-planar-edge-cases.json";

export async function makeBentPlanarEdgeFixture(elbow:readonly number[]=fixture.elbow,reversed=false){
 let source=await makeCoplanarSolidFixture();
 const anchor="#3411=IFCPOLYLINE((#2700,#3400));";
 assert.equal(source.split(anchor).length,2);
 const condition=reversed?"#3400,#3450,#2700":"#2700,#3450,#3400";
 const vertex=elbow.map(value=>Number.isInteger(value)?value+".":String(value)).join(",");
 source=source.replace(anchor,"#3411=IFCPOLYLINE(("+condition+"));\n#3450=IFCCARTESIANPOINT(("+vertex+"));");
 if(reversed){
  const edge="#3410=IFCEDGECURVE(#2750,#3401,#3411,.T.);";
  assert.equal(source.split(edge).length,2);
  source=source.replace(edge,edge.replace(".T.",".F."));
 }
 return source;
}
