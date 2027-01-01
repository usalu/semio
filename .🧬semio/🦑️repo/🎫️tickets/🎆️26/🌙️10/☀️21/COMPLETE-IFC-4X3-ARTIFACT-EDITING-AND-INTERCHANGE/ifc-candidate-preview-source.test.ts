/** 🧪 Compares prepared and committed native STEP projections for edit history. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {makeImplicitPlanarBoundsFixture} from "./ifc-implicit-planar-bounds-fixture.ts";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const load=async(file:string)=>import(pathToFileURL(resolve(root,file)).href);
const [{parseIfc4x3Step,ifcReal},{IfcEditHistory},{planIfc4x3SourceHistory,inspectIfc4x3Source},{inspectLocalPlacement,localPlacementMutation}]=await Promise.all([
 load("🚪️io/step.ts"),load("🧬️schema/🧬️mutations/🟦️.ts"),load("🧪️prototype/source-edits.ts"),load("🧪️prototype/local-placement.ts"),
]);

test("candidate STEP spans match commit, undo and redo against original lexical source",async()=>{
 const original=await makeImplicitPlanarBoundsFixture(),snapshot=await parseIfc4x3Step(original);
 const history=await IfcEditHistory.create(snapshot);
 const target=await inspectLocalPlacement(snapshot,1001n,{});
 expect(target?.point).toBe(47n);
 expect(target?.copy?.owner).toBe(1003n);
 const change=localPlacementMutation(target,{kind:"aggregate",value:[12,0,0].map(ifcReal)});
 const edits=async(pending?)=>{
  const plan=await planIfc4x3SourceHistory(history,{},pending);
  return plan&&inspectIfc4x3Source(original,plan);
 };
 let latest;
 const inspect=async(event,read)=>{
  const pending={event,snapshot:await read()};
  expect(await edits({...pending,event:{...event,revision:event.revision+1}})).toBeUndefined();
  latest=await edits(pending);
 };
 await history.executeAsync(change,0,{},inspect);
 expect(latest).toEqual(await edits());
 const rendered=async(edits)=>Promise.all(edits.map(async edit=>[edit.start,edit.end,typeof edit.text==="string"?edit.text:await edit.text.text()]));
 expect((await rendered(latest)).some(([, , text])=>text.includes("IFCCARTESIANPOINT((12.,0.,0.))"))).toBe(true);
 const moved=latest;
 await history.undoAsync(1,{},inspect);
 expect(latest).toEqual(await edits());
 expect(latest).toEqual([]);
 await history.redoAsync(2,{},inspect);
 expect(latest).toEqual(await edits());
 expect(await rendered(latest)).toEqual(await rendered(moved));
});
