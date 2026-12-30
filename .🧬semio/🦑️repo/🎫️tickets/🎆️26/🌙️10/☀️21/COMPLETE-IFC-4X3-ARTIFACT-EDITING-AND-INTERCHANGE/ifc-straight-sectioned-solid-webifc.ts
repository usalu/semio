/** 🏛️ Reads the source identities of the straight and retained curved sectioned solids independently. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import {makeStraightSectionedSolid,root} from "./ifc-straight-sectioned-solid-fixture.ts";
import vector from "./ifc-straight-sectioned-solid.json";

const engine=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");
const lib=createRequire(resolve(engine,"package.json"))(resolve(engine,"web-ifc-api-node.js"));
const api=new lib.IfcAPI();
await api.Init();
const official=await readFile(resolve(root,"🧪️fixtures/official/sectioned-solid-horizontal.ifc"));
assert.equal(createHash("sha256").update(official).digest("hex"),"89a424cc27f58130d40642b369b93a9b5fb04df2804f1f52ec3fac457f34c025");
function inspect(source:Uint8Array,item:number,sectionType:string,stations:number[]){
  const model=api.OpenModel(source);
  try{
    const solid=api.GetLine(model,item);
    assert.equal(solid.CrossSections.length,stations.length);
    assert.equal(solid.CrossSectionPositions.length,stations.length);
    assert.ok(solid.CrossSections.every((entry:{value:number})=>entry.value===solid.CrossSections[0].value));
    const directrix=api.GetLine(model,solid.Directrix.value);
    assert.equal(api.GetNameFromTypeCode(directrix.type).toUpperCase(),sectionType);
    const positions=solid.CrossSectionPositions.map((row:{value:number})=>{
      const axes=api.GetLine(model,row.value),point=api.GetLine(model,axes.Location.value);
      assert.equal(point.BasisCurve.value,solid.Directrix.value);
      assert.equal(axes.Axis,null);
      assert.equal(axes.RefDirection,null);
      return point.DistanceAlong.value;
    });
    assert.deepEqual(positions,stations);
    return {item,curve:solid.Directrix.value,profile:solid.CrossSections[0].value,positions};
  }finally{api.CloseModel(model);}
}
const rows=[inspect(Buffer.from(await makeStraightSectionedSolid()),vector.item,"IFCPOLYLINE",vector.stations),inspect(official,116,"IFCGRADIENTCURVE",[300,600])];
api.Dispose();
console.log(JSON.stringify({reference:"WebIFC 0.0.81",rows}));
