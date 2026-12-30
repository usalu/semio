/** 📐 Proves native section-station history changes only the authorized STEP records. */
import assert from "node:assert/strict";
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {Box3,BoxGeometry,Vector3} from "three";
import {root,makeStraightSectionedSolid} from "./ifc-straight-sectioned-solid-fixture.ts";
import vector from "./ifc-section-station-edit.json";

const target=resolve(root,"🧪️prototype/section-station-edit.ts");
const {inspectSectionStationEdit,sectionStationDiff}=await import(pathToFileURL(target).href);
const {parseIfc4x3Step,ifcNumber}=await import(pathToFileURL(resolve(root,"🚪️io/step.ts")).href);
const {extractIfc4x3Triangles}=await import(pathToFileURL(resolve(root,"🚪️io/geometry.ts")).href);
const {IfcEditHistory}=await import(pathToFileURL(resolve(root,"🧬️schema/🧬️mutations/🟦️.ts")).href);

const product=BigInt(vector.product),item=BigInt(vector.item);
const inspect=(snapshot:any,control={})=>inspectSectionStationEdit(snapshot,product,item,control);
const bounds=(mesh:{positions:[number,number,number][]})=>{
  const box=new Box3().setFromPoints(mesh.positions.map(coords=>new Vector3(...coords)));
  return [box.min.toArray(),box.max.toArray()];
};

test("shared reference, malformed axes and alternative station semantics are refused",async()=>{const src=await makeStraightSectionedSolid(),terminator="ENDSEC;\nEND-ISO-10303-21;",cases=[src.replace(terminator,"#41=IFCAXIS2PLACEMENTLINEAR(#36,$,$);\n"+terminator),src.replace("(#37,#38)","(#37,#37)"),src.replace("#37=IFCAXIS2PLACEMENTLINEAR(#35,$,$)","#37=IFCAXIS2PLACEMENTLINEAR(#35,#2,$)"),src.replace("IFCLENGTHMEASURE(2.),$,$,$,#34","IFCLENGTHMEASURE(2.),1.,$,$,#34"),src.replace("IFCLENGTHMEASURE(2.),$,$,$,#34","IFCPARAMETERVALUE(2.),$,$,$,#34"),src.replace("IFCLENGTHMEASURE(8.),$,$,$,#34","IFCLENGTHMEASURE(21.),$,$,$,#34"),src.replace("#33=IFCCARTESIANPOINT((25.,7.,2.))","#33=IFCCARTESIANPOINT((25.,7.,3.))"),src.replace("IFCPOLYLINE((#32,#33))","IFCPOLYLINE((#32,#33,#32))")];for(const text of cases){expect(text).not.toBe(src);expect(await inspect(await parseIfc4x3Step(text))).toBeUndefined()}const signal=new AbortController();signal.abort();await expect(inspect(await parseIfc4x3Step(src),{signal:signal.signal})).rejects.toThrow()});
