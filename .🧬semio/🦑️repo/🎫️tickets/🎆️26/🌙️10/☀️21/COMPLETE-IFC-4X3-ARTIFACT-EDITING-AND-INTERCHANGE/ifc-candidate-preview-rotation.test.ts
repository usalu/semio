/** 🧪 Verifies exact source certification of private native IFC rotation. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {makePrivateSolidPlacementFixture} from "./ifc-private-solid-placement-fixture.ts";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const load=async(file:string)=>import(pathToFileURL(resolve(root,file)).href);
const [{parseIfc4x3Step},{IfcEditHistory},{planIfc4x3SourceHistory,inspectIfc4x3Source,spliceIfc4x3SourceBlob},
 {inspectLocalPlacement},{rotateIfc4x3LocalPlacement},{prepareIfcAuthoredSolidWorld}]=await Promise.all([
 load("🚪️io/step.ts"),load("🧬️schema/🧬️mutations/🟦️.ts"),load("🧪️prototype/source-edits.ts"),
 load("🧪️prototype/local-placement.ts"),load("🧪️prototype/local-rotation.ts"),load("🚪️io/geometry/authored-solid-world.ts"),
]);

test("candidate rotation adds private optional IFC directions to the placed solid and preserves source",async()=>{
 const original=await makePrivateSolidPlacementFixture(),snapshot=await parseIfc4x3Step(original);
 const history=await IfcEditHistory.create(snapshot),blob=new Blob([original]),controller=new AbortController();
 const target=await inspectLocalPlacement(snapshot,1001n,{});
 expect(target?.copy).toBeUndefined();
 expect(target?.point).toBe(8001n);
 const mutation=await rotateIfc4x3LocalPlacement(snapshot,1001n,Math.PI/4);
 expect(mutation?.diff.entities.modified.map(row=>row.id)).toEqual([8000n]);
 const source=async(pending?)=>{
  const plan=await planIfc4x3SourceHistory(history,{},pending);
  const edits=plan&&await inspectIfc4x3Source(original,plan);
  return edits&&(await spliceIfc4x3SourceBlob(blob,original,edits,{}))?.text();
 };
 let payload;
 await history.executeAsync(mutation,0,{},async(event,read)=>{
  const candidate=await read();
  payload=await source({event,snapshot:candidate});
  expect(payload).toContain("#8000=IFCAXIS2PLACEMENT3D(#8001,#8002,#8003);");
  const proof=await prepareIfcAuthoredSolidWorld(payload,{signal:controller.signal,current:()=>{}},{});
  expect(await proof.matches(candidate)).toBe(true);
  expect((await proof.project(1001n)).positions).toHaveLength(16);
 });
 expect(await source()).toEqual(payload);
 await history.undoAsync(1,{});
 expect(await source()).toEqual(original);
 await history.redoAsync(2,{});
 expect(await source()).toEqual(payload);
});
