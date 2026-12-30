/** 🎚️ Proves that an original curved IFC4.3 section can author exact native distance slots. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import fixture from "./ifc-fixed-station-cases.json";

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
  expect(proof.stations.map(({id,value}:{id:bigint;value:number})=>[String(id),value])).toEqual(fixture.before.map(value=>[fixture.item,value]));
  expect(proof.length).toBeCloseTo(fixture.curveLength,8);
  expect(()=>sectionStationDiff(proof,[0,fixture.curveLength])).toThrow("section.station-span");
  expect(()=>sectionStationDiff(proof,[1,fixture.curveLength+1])).toThrow("section.station-range");
  const history=await IfcEditHistory.create(snapshot,"persistedLocal");
  const diff=sectionStationDiff(proof,fixture.after);
  expect(diff.entities?.modified?.map(({id}:{id:bigint})=>String(id))).toEqual([fixture.item]);
  expect(diff.entities.modified[0].diff.args.modified.map(({index}:{index:number})=>index)).toEqual([3,4]);
  await history.executeAsync({mutation:"applyDiff",diff},history.revision);
  const edited=await history.readSnapshot(), changed=await extractIfc4x3Triangles(edited);
  const mesh=changed.artifact?.find((entry:{productId:bigint;entityId:bigint})=>entry.productId===product&&entry.entityId===item);
  expect(mesh?.indices.length).toBeGreaterThan(100);
  const plan=await planIfc4x3SourceHistory(history,{});
  expect(plan).toBeDefined();
  const edits=await inspectIfc4x3Source(source,plan,{},(name:string,value:{kind:string})=>Promise.resolve(name==="IFCLENGTHMEASURE"&&["real","integer"].includes(value.kind)));
  expect(edits).toHaveLength(2);
  const encoded=await spliceIfc4x3SourceBlob(new Blob([source]),source,edits,{});
  const expected=source.replace("IFCLENGTHMEASURE(300.), IFCLENGTHMEASURE(600.), #121","IFCLENGTHMEASURE(325.), IFCLENGTHMEASURE(575.), #121");
  expect(await encoded?.text()).toBe(expected);
  expect(await inspectIfc4x3Source(source.replace("IFCLENGTHMEASURE(300.), IFCLENGTHMEASURE(600.), #121","IFCLENGTHMEASURE(301.), IFCLENGTHMEASURE(600.), #121"),plan,{},(name:string,value:{kind:string})=>Promise.resolve(name==="IFCLENGTHMEASURE"&&["real","integer"].includes(value.kind)))).toBeUndefined();
  const exportHistory=async()=>{const p=await planIfc4x3SourceHistory(history,{}),e=await inspectIfc4x3Source(source,p,{},(name:string,value:{kind:string})=>Promise.resolve(name==="IFCLENGTHMEASURE"&&["real","integer"].includes(value.kind)));return (await spliceIfc4x3SourceBlob(new Blob([source]),source,e,{}))?.text();};
  await history.undoAsync(history.revision);expect(await exportHistory()).toBe(source);
  await history.redoAsync(history.revision);expect(await exportHistory()).toBe(expected);
});


test("shared sweep or mapped representation and unsupported trim refuse",async()=>{for(const inserted of ["#999993=IFCREPRESENTATIONMAP(#120,#122);","#999993=IFCSHAPEREPRESENTATION(#17,'Body','AdvancedSweptSolid',(#113));"]){const changed=source.replace("ENDSEC;\nEND-ISO-10303-21;",inserted+"\nENDSEC;\nEND-ISO-10303-21;");expect(changed).not.toBe(source);expect(await inspectSectionStationEdit(await parseIfc4x3Step(changed),product,item)).toBeUndefined();}const changed=source.replace("IFCLENGTHMEASURE(300.), IFCLENGTHMEASURE(600.), #121","IFCPARAMETERVALUE(300.), IFCLENGTHMEASURE(600.), #121");expect(await inspectSectionStationEdit(await parseIfc4x3Step(changed),product,item)).toBeUndefined();});
test("caller cancellation during fixed source proof is propagated",async()=>{const abort=new AbortController();await expect(inspectSectionStationEdit(await parseIfc4x3Step(source),product,item,{signal:abort.signal,progress({phase}:{phase:string}){if(phase==="fixed-station-geometry")abort.abort();}})).rejects.toBeDefined();});

test("one changed slot is one reversible token and equivalent inputs are a no-op",async()=>{const snapshot=await parseIfc4x3Step(source),proof=await inspectSectionStationEdit(snapshot,product,item);expect(sectionStationDiff(proof,[300,600]).entities.modified).toEqual([]);const h=await IfcEditHistory.create(snapshot,"persistedLocal");await h.executeAsync({mutation:"applyDiff",diff:sectionStationDiff(proof,[325,600])},h.revision);const plan=await planIfc4x3SourceHistory(h,{}),edits=await inspectIfc4x3Source(source,plan,{},(n:string,v:{kind:string})=>Promise.resolve(n==="IFCLENGTHMEASURE"&&["real","integer"].includes(v.kind)));expect(edits).toHaveLength(1);const out=await spliceIfc4x3SourceBlob(new Blob([source]),source,edits,{});expect(await out.text()).toBe(source.replace("IFCLENGTHMEASURE(300.), IFCLENGTHMEASURE(600.), #121","IFCLENGTHMEASURE(325.), IFCLENGTHMEASURE(600.), #121"));});
