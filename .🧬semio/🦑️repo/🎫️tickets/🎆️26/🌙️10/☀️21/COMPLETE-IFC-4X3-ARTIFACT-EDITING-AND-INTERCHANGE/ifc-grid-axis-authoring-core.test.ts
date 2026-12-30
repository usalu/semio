import {test,expect} from "bun:test";
import Ajv from "ajv/dist/2020";
import {IfcEditHistory} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🟦️.ts";
import {parseIfc4x3Step} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import {inspectIfc4x3Source,planIfc4x3SourceHistory,spliceIfc4x3SourceBlob} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/source-edits.ts";
import {inspectGridAxisTags,prepareGridAxisTag} from "./ifc-grid-axis-authoring-core.ts";
import cases from "./ifc-grid-axis-authoring-cases.json";
import schema from "./ifc-grid-axis-authoring-cases.schema.json";

const fixture=Bun.file("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/grid-placement.ifc");

test("authored grid axis tag changes exactly one token and replays its native history",async()=>{
 expect(new Ajv({strict:true}).compile(schema)(cases)).toBe(true);
 const bytes=await fixture.arrayBuffer(),original=new Blob([bytes]),raw=await original.text(),snapshot=await parseIfc4x3Step(raw);
 const tags=await inspectGridAxisTags(snapshot,BigInt(cases.grid),{});
 expect(tags).toHaveLength(10);
 const axis=tags.find(tag=>tag.axis===BigInt(cases.axis))!;
 expect(axis).toMatchObject({curve:BigInt(cases.curve),tag:cases.previous,editable:true});
 expect(await prepareGridAxisTag(snapshot,axis,cases.previous,{})).toBeUndefined();
 await expect(prepareGridAxisTag(snapshot,{...axis,tag:"stale"},cases.proposed,{})).rejects.toThrow("grid.axisStale");
 const history=await IfcEditHistory.create(snapshot),mutation=await prepareGridAxisTag(snapshot,axis,cases.proposed,{});
 await history.executeAsync(mutation!,history.revision);
 const exportSource=async()=>{
  const plan=await planIfc4x3SourceHistory(history,{});
  const edits=await inspectIfc4x3Source(raw,plan!,{});
  return (await spliceIfc4x3SourceBlob(original,raw,edits!,{}))!.text();
 };
 const expected=raw.replace(cases.recordBefore,cases.recordAfter);
 expect(expected).not.toBe(raw);
 expect((await exportSource())===expected).toBe(true);
 await history.undoAsync(history.revision);
 expect((await exportSource())===raw).toBe(true);
 await history.redoAsync(history.revision);
 expect((await exportSource())===expected).toBe(true);
 await Bun.write(new URL("./🗑️generated/grid-axis-tag-core.ifc",import.meta.url),expected);
});

test("shared axis roster refuses an edit",async()=>{
 const snapshot=await parseIfc4x3Step(await fixture.text());
 const original=(await inspectGridAxisTags(snapshot,BigInt(cases.grid),{})).find(tag=>tag.axis===BigInt(cases.axis))!;
 const grid=snapshot.entities.find(entity=>entity.id===BigInt(cases.grid))!;
 const shared={...snapshot,entities:[...snapshot.entities,{...grid,id:8501n}]};
 const tags=await inspectGridAxisTags(shared,BigInt(cases.grid),{});
 expect(tags.find(tag=>tag.axis===original.axis)?.editable).toBe(false);
 await expect(prepareGridAxisTag(shared,original,cases.proposed,{})).rejects.toThrow("grid.axisStale");
});
