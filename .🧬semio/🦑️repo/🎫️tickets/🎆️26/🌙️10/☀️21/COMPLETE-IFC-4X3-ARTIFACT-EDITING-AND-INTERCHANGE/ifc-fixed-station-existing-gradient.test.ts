import "./ifc-fixed-station-preload.ts";
/** 🎚️ Proves that an original curved IFC4.3 section can author exact native distance slots. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import fixture from "./ifc-gradient-station-edit.json";

const {inspectSectionStationEdit,sectionStationDiff}=await import(pathToFileURL(resolve(root,"🧪️prototype/section-station-edit.ts")).href);
const {parseIfc4x3Step}=await import(pathToFileURL(resolve(root,"🚪️io/step.ts")).href);
const {extractIfc4x3Triangles}=await import(pathToFileURL(resolve(root,"🚪️io/geometry.ts")).href);
const {IfcEditHistory}=await import(pathToFileURL(resolve(root,"🧬️schema/🧬️mutations/🟦️.ts")).href);
const {inspectIfc4x3Source,planIfc4x3SourceHistory,spliceIfc4x3SourceBlob}=await import(pathToFileURL(resolve(root,"🧪️prototype/source-edits.ts")).href);
const source=await Bun.file(resolve(root,"🧪️fixtures/official",fixture.file)).text();
const product=BigInt(fixture.product),item=BigInt(fixture.item);

test("official gradient section edits a single history entry and exactly two authored distance tokens",async()=>{
  const snapshot=await parseIfc4x3Step(source);
  const proof=await inspectSectionStationEdit(snapshot,product,item);
  expect(proof).toBeDefined();
  expect(proof.stations.map(({id,value}:{id:bigint;value:number})=>[String(id),value])).toEqual(fixture.points.map((id,i)=>[id,fixture.before[i]]));
  expect(proof.length).toBeCloseTo(fixture.curveLength,8);
  expect(()=>sectionStationDiff(proof,[0,fixture.curveLength])).toThrow("section.station-span");
  expect(()=>sectionStationDiff(proof,[1,fixture.curveLength+1])).toThrow("section.station-range");
  const history=await IfcEditHistory.create(snapshot,"persistedLocal");
  const diff=sectionStationDiff(proof,fixture.after);
  expect(diff.entities?.modified?.map(({id}:{id:bigint})=>String(id))).toEqual(fixture.points);
  await history.executeAsync({mutation:"applyDiff",diff},history.revision);
  const edited=await history.readSnapshot(), changed=await extractIfc4x3Triangles(edited);
  const mesh=changed.artifact?.find((entry:{productId:bigint;entityId:bigint})=>entry.productId===product&&entry.entityId===item);
  expect(mesh?.indices.length).toBeGreaterThan(100);
  const plan=await planIfc4x3SourceHistory(history,{});
  expect(plan).toBeDefined();
  const edits=await inspectIfc4x3Source(source,plan,{},(name:string,value:{kind:string})=>Promise.resolve(name==="IFCLENGTHMEASURE"&&["real","integer"].includes(value.kind)));
  expect(edits).toHaveLength(2);
  const encoded=await spliceIfc4x3SourceBlob(new Blob([source]),source,edits,{});
  let expected=source;
  for(let i=0;i<fixture.points.length;i++){
    const id=fixture.points[i],before=fixture.before[i],after=fixture.after[i];
    const marker="#"+id+" = IFCPOINTBYDISTANCEEXPRESSION(IFCLENGTHMEASURE("+before+".)";
    expect(expected).toContain(marker);
    expected=expected.replace(marker,marker.replace("("+before+".)","("+after+".)"));
  }
  expect(await encoded?.text()).toBe(expected);
});

test("curved native station proof declines shared, misframed or cancelled source",async()=>{
  const derivative=source.replace("#127 = IFCSHAPEREPRESENTATION(", "#999994 = IFCREPRESENTATIONMAP(#28,#127);\n#127 = IFCSHAPEREPRESENTATION(");
  expect(derivative).not.toBe(source);
  expect(await inspectSectionStationEdit(await parseIfc4x3Step(derivative),product,item)).toBeUndefined();
  const misplaced=source.replace("IFCLENGTHMEASURE(300.), $, $, $, #79","IFCLENGTHMEASURE(300.), $, $, $, #54");
  expect(misplaced).not.toBe(source);
  expect(await inspectSectionStationEdit(await parseIfc4x3Step(misplaced),product,item)).toBeUndefined();
  const snapshot=await parseIfc4x3Step(source),abort=new AbortController();
  const cancelled=inspectSectionStationEdit(snapshot,product,item,{signal:abort.signal,progress({phase}: {phase:string}){
    if(phase==="section-station-curve")abort.abort();
  }});
  await expect(cancelled).rejects.toMatchObject({code:"io.cancelled"});
  const sentinel=new Error("progress caller failed");
  await expect(inspectSectionStationEdit(snapshot,product,item,{progress({phase}: {phase:string}){
    if(phase==="section-station-curve")throw sentinel;
  }})).rejects.toBe(sentinel);
});
