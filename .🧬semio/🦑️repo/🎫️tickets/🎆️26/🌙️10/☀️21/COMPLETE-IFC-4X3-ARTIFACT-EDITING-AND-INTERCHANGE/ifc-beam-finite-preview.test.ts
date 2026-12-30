import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {validRectangularColumnPreview} from "./ifc-column-preview-guard.ts";
import vector from "./ifc-beam-preview-collapse.json";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any"),ticket=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️10/☀️21/COMPLETE-IFC-4X3-ARTIFACT-EDITING-AND-INTERCHANGE");
const {parseIfc4x3Step,ifcReal,writeIfc4x3Step}=await import(root+"/🚪️io/step.ts"),{declaredField}=await import(root+"/🧪️prototype/model-fields.ts"),{inspectExtrusionDepth,beamDimensionsDiff}=await import(root+"/🧪️prototype/extrusion.ts"),{duplicateIfc4x3BeamDiff}=await import(root+"/🧪️prototype/duplicate-wall.ts"),{IfcEditHistory}=await import(root+"/🧬️schema/🧬️mutations/🟦️.ts"),{extractIfc4x3Triangles}=await import(root+"/🚪️io/geometry.ts");
const input=await readFile(process.env.IFC_BEAM_PREVIEW_FIXTURE??resolve(ticket,"🗑️generated/ifc-beam-authored.ifc"),"utf8");
async function mesh(snapshot:any,id:bigint){const outcome=await extractIfc4x3Triangles(snapshot,{});return outcome.artifact?.find((m:any)=>m.productId===id);}

test("beam staging rejects collapsed resize and duplicate without history",async()=>{
 for(const source of [input,input.replace("#27=IFCDIRECTION((0.,1.,0.));","#27=IFCDIRECTION((0.8660254037844386,0.5,0.));")]){
  const snapshot=await parseIfc4x3Step(source),beam=snapshot.entities.find((e:any)=>e.name==="IFCBEAM")!,find=(id:bigint)=>snapshot.entities.find((e:any)=>e.id===id)!,shape=find(declaredField(beam,"REPRESENTATION").value.value),body=find(declaredField(shape,"REPRESENTATIONS").value.value[0].value),solid=find(declaredField(body,"ITEMS").value.value[0].value),target=await inspectExtrusionDepth(snapshot,beam.id,solid.id,{});
  expect(target?.section).toBeDefined();expect(validRectangularColumnPreview(await mesh(snapshot,beam.id))).toBe(true);
  const resize=beamDimensionsDiff(target!,ifcReal(target!.value),ifcReal(vector.collapsedWidth),ifcReal(target!.section!.height.value));
  const duplicate=await duplicateIfc4x3BeamDiff(snapshot,{beamId:beam.id,guid:vector.copyGuid,offset:{x:vector.largeOffset,y:0}},{}),copy=duplicate.entities?.added?.find((row:any)=>row.entity.name==="IFCBEAM")!.entity;
  for(const [diff,id,item] of [[resize,beam.id,solid.id],[duplicate,copy.id,undefined]] as const){
   const h=await IfcEditHistory.create(snapshot),before=await writeIfc4x3Step(snapshot);
   await expect(h.executeAsync({mutation:"applyDiff",diff},0,{},async(_event:any,read:any)=>{const candidate=await mesh(await read(),id);if(!candidate || (item!==undefined && candidate.entityId!==item) || !validRectangularColumnPreview(candidate))throw Error("beam.section-unrepresentable");})).rejects.toThrow("beam.section-unrepresentable");
   expect(h.revision).toBe(0);expect(h.canUndo).toBe(false);expect(h.canRedo).toBe(false);expect(await writeIfc4x3Step(h.snapshot)).toBe(before);
  }
 }
});
