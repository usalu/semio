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

test("a private station command changes two native distance expressions in a single reversible history entry",async()=>{
  const source=await parseIfc4x3Step(await makeStraightSectionedSolid());
  const proof=await inspect(source);
  assert.ok(proof);
  expect(proof.length).toBe(vector.extent);
  expect(proof.stations.map((station:{id:bigint;value:number})=>[Number(station.id),station.value])).toEqual(vector.stationPoints.map((id,i)=>[id,vector.before[i]]));
  const history=await IfcEditHistory.create(source,"persistedLocal");
  const diff=sectionStationDiff(proof,vector.after);
  expect(diff.entities.modified.map((change:{id:bigint})=>Number(change.id))).toEqual(vector.stationPoints);
  await history.executeAsync({mutation:"applyDiff",diff},history.revision);
  const reopened=await history.readSnapshot();
  const nativeChanges=reopened.entities.filter((entry:any,index:number)=>JSON.stringify(entry,(_key,value)=>typeof value==="bigint"?String(value):value)!==JSON.stringify(source.entities[index],(_key,value)=>typeof value==="bigint"?String(value):value));
  expect(nativeChanges.map((entry:{id:bigint})=>Number(entry.id))).toEqual(vector.stationPoints);
  expect(nativeChanges.map((entry:any)=>ifcNumber(entry.args[0].value.items[0]))).toEqual(vector.after);
  expect(bounds((await extractIfc4x3Triangles(source)).artifact[0])).toEqual(vector.initialBounds);
  const mesh=(await extractIfc4x3Triangles(reopened)).artifact[0];
  const extentX=vector.after[1]!-vector.after[0]!,oracle=new BoxGeometry(extentX,4,2);
  oracle.translate(5+vector.after[0]!+extentX/2,7,2);
  oracle.computeBoundingBox();
  expect(bounds(mesh)).toEqual([oracle.boundingBox!.min.toArray(),oracle.boundingBox!.max.toArray()]);
  expect(bounds(mesh)).toEqual(vector.updatedBounds);
  await history.undoAsync(history.revision);
  expect(bounds((await extractIfc4x3Triangles(await history.readSnapshot())).artifact[0])).toEqual(vector.initialBounds);
  await history.redoAsync(history.revision);
  expect(bounds((await extractIfc4x3Triangles(await history.readSnapshot())).artifact[0])).toEqual(vector.updatedBounds);
});

test("shared station, shared Body and invalid range refuse destructive ambiguity",async()=>{
  const source=await makeStraightSectionedSolid();
  const end="ENDSEC;\nEND-ISO-10303-21;";
  for(const record of [
    "#41=IFCAXIS2PLACEMENTLINEAR(#35,$,$);",
    "#41=IFCREPRESENTATIONMAP(#4,#14);",
  ]){
    expect(await inspect(await parseIfc4x3Step(source.replace(end,record+"\n"+end)))).toBeUndefined();
  }
  const proof=await inspect(await parseIfc4x3Step(source));
  assert.ok(proof);
  for(const stations of [[8,8],[9,8],[-1,8],[0,21],[NaN,8]])expect(()=>sectionStationDiff(proof,stations)).toThrow();
  expect(sectionStationDiff(proof,vector.before).entities.modified).toEqual([]);
});
