import {expect,test} from "bun:test";
import {readFile,writeFile} from "node:fs/promises";
import {resolve} from "node:path";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any"),ticket=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️10/☀️21/COMPLETE-IFC-4X3-ARTIFACT-EDITING-AND-INTERCHANGE");
const {parseIfc4x3Step,writeIfc4x3Step,ifcReal}=await import(root+"/🚪️io/step.ts"),{IfcEditHistory}=await import(root+"/🧬️schema/🧬️mutations/🟦️.ts"),{inspectExtrusionDepth}=await import(root+"/🧪️prototype/extrusion.ts"),{inspectLocalPlacement,localPlacementMutation}=await import(root+"/🧪️prototype/local-placement.ts"),{duplicateIfc4x3WallDiff}=await import(root+"/🧪️prototype/duplicate-wall.ts"),{deleteIfc4x3OccurrenceDiff}=await import(root+"/🧪️prototype/delete-occurrence.ts");
test("reopened rotated beam exposes length and placement edits, rejects wall duplication, and deletes reversibly",async()=>{
  const text=await readFile(resolve(ticket,"🗑️generated/ifc-beam-authored.ifc"),"utf8"),snapshot=await parseIfc4x3Step(text),before=await writeIfc4x3Step(snapshot),history=await IfcEditHistory.create(snapshot);
  const depth=await inspectExtrusionDepth(snapshot,41n,38n,{}),placement=await inspectLocalPlacement(snapshot,41n,{});expect(depth?.value).toBe(4);expect(placement?.coordinates).toEqual([-1,2,0.3]);
  await expect(duplicateIfc4x3WallDiff(snapshot,{wallId:41n,offset:{x:1,y:0},guid:"0LLLLLLLLLLLLLLLLLLLLL"},{})).rejects.toThrow("duplicate.wall");
  await history.executeAsync({mutation:"setEntityValue",id:depth!.item,index:depth!.index,path:[],value:ifcReal(5)},0);const withLength=history.snapshot;
  const next=await inspectLocalPlacement(withLength,41n,{});expect(next).toBeDefined();await history.executeAsync(localPlacementMutation(next!,{kind:"aggregate",value:[ifcReal(-0.5),ifcReal(2),ifcReal(0.3)]}),1);
  const edited=await writeIfc4x3Step(history.snapshot);await writeFile(resolve(ticket,"🗑️generated/ifc-beam-edited.ifc"),edited);await history.undoAsync(2);await history.undoAsync(3);expect(await writeIfc4x3Step(history.snapshot)).toBe(before);await history.redoAsync(4);await history.redoAsync(5);expect(await writeIfc4x3Step(history.snapshot)).toBe(edited);
  const reopened=await parseIfc4x3Step(edited),check=await inspectExtrusionDepth(reopened,41n,38n,{}),moved=await inspectLocalPlacement(reopened,41n,{});expect(check?.value).toBe(5);expect(moved?.coordinates).toEqual([-0.5,2,0.3]);
  const removal=await deleteIfc4x3OccurrenceDiff(reopened,41n,{}),deleted=await IfcEditHistory.create(reopened);await deleted.executeAsync({mutation:"applyDiff",diff:removal},0);expect(deleted.snapshot.entities.some((e:any)=>e.id===41n)).toBe(false);await deleted.undoAsync(1);expect(await writeIfc4x3Step(deleted.snapshot)).toBe(edited);await deleted.redoAsync(2);expect(deleted.snapshot.entities.some((e:any)=>e.id===41n)).toBe(false);
});
