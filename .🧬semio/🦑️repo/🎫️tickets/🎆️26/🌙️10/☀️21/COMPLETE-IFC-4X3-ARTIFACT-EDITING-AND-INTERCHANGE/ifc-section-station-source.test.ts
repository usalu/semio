/** 📜 Keeps unrelated source bytes intact when retained native section stations change. */
import assert from "node:assert/strict";
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {root,makeStraightSectionedSolid} from "./ifc-straight-sectioned-solid-fixture.ts";

const directory=resolve(root,"🧪️prototype");
const target=resolve(directory,"section-station-edit.ts"),sourceEdits=resolve(directory,"source-edits.ts");
const {inspectSectionStationEdit,sectionStationDiff}=await import(pathToFileURL(target).href);
const {inspectIfc4x3Source,planIfc4x3SourceHistory,spliceIfc4x3SourceBlob}=await import(pathToFileURL(sourceEdits).href);
const {parseIfc4x3Step,ifcNumber,ifcReal}=await import(pathToFileURL(resolve(root,"🚪️io/step.ts")).href);
const {IfcEditHistory}=await import(pathToFileURL(resolve(root,"🧬️schema/🧬️mutations/🟦️.ts")).href);

const measure=(name:string,value:{kind:string})=>Promise.resolve(name==="IFCLENGTHMEASURE"&&["real","integer"].includes(value.kind)&&ifcNumber(value)>=0);

test("station source export preserves BOM, CRLF, unrelated real lexemes and comments",async()=>{
  const text=(await makeStraightSectionedSolid()).replace("IFCLENGTHMEASURE(2.),$,$,$,#34","IFCLENGTHMEASURE(2),$,$,$,#34").replace("#35=IFCPOINT","/* station bounds */\n#35=IFCPOINT").replaceAll("\n","\r\n");
  const original=new Blob(["\uFEFF",text]);
  const history=await IfcEditHistory.create(await parseIfc4x3Step(text),"persistedLocal");
  const target=await inspectSectionStationEdit(await history.readSnapshot(),16n,13n,{});
  assert.ok(target);
  await history.executeAsync({mutation:"applyDiff",diff:sectionStationDiff(target,[1,11])},history.revision);
  const plan=await planIfc4x3SourceHistory(history,{});
  assert.ok(plan);
  const edits=await inspectIfc4x3Source(text,plan,{},measure);
  expect(edits).toHaveLength(2);
  const output=await spliceIfc4x3SourceBlob(original,text,edits,{});
  assert.ok(output);
  const expected=text.replace("IFCLENGTHMEASURE(2),$,$,$,#34","IFCLENGTHMEASURE(1.),$,$,$,#34").replace("IFCLENGTHMEASURE(8.),$,$,$,#34","IFCLENGTHMEASURE(11.),$,$,$,#34");
  expect(Buffer.from(await output.arrayBuffer())).toEqual(Buffer.from("\uFEFF"+expected));
  await history.undoAsync(history.revision);
  expect((await planIfc4x3SourceHistory(history,{})).entities.size).toBe(0);
});

test("station-shaped lexical plan rejects a different original owner and wrapper",async()=>{
  const text=await makeStraightSectionedSolid();
  const history=await IfcEditHistory.create(await parseIfc4x3Step(text),"persistedLocal");
  const proof=await inspectSectionStationEdit(await history.readSnapshot(),16n,13n,{});
  assert.ok(proof);
  await history.executeAsync({mutation:"applyDiff",diff:sectionStationDiff(proof,[1,8])},history.revision);
  const plan=await planIfc4x3SourceHistory(history,{});
  assert.ok(plan);
  const wrongOwner=text.replace("#35=IFCPOINTBYDISTANCEEXPRESSION","#35=IFCFOO");
  const wrongValue=text.replace("IFCLENGTHMEASURE(2.),$,$,$,#34","IFCPARAMETERVALUE(2.),$,$,$,#34");
  expect(await inspectIfc4x3Source(wrongOwner,plan,{},measure)).toBeUndefined();
  expect(await inspectIfc4x3Source(wrongValue,plan,{},measure)).toBeUndefined();
});
