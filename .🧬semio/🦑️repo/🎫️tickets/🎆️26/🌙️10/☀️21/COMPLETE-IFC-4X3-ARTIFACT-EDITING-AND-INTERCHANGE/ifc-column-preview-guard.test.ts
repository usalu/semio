import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { validRectangularColumnPreview } from "./ifc-column-preview-guard.ts";
import cases from "./ifc-column-preview-guard-cases.json";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any"), ticket=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️10/☀️21/COMPLETE-IFC-4X3-ARTIFACT-EDITING-AND-INTERCHANGE");
const {parseIfc4x3Step,ifcReal,writeIfc4x3Step}=await import(root+"/🚪️io/step.ts"),{declaredField}=await import(root+"/🧪️prototype/model-fields.ts"),{inspectExtrusionDepth,beamDimensionsDiff}=await import(root+"/🧪️prototype/extrusion.ts"),{IfcEditHistory}=await import(root+"/🧬️schema/🧬️mutations/🟦️.ts"),{extractIfc4x3Triangles}=await import(root+"/🚪️io/geometry.ts");

test("neutral boxes include duplicated per-face storage and refuse collapsed corners",()=>{
 const faces=[0,2,1,0,3,2,4,5,6,4,6,7,0,1,5,0,5,4,1,2,6,1,6,5,2,3,7,2,7,6,3,0,4,3,4,7];
 for(const row of cases){const positions=Array.from({length:8},(_,i)=>[row.translate+((i^(i>>1))&1?row.width/2:-row.width/2),(i&2)?1:0,(i&4)?1:0]);const packed={positions,indices:faces};expect(validRectangularColumnPreview(packed)).toBe(row.expected);const expanded={positions:faces.map(i=>positions[i]!),indices:faces.map((_,i)=>i)};expect(validRectangularColumnPreview(expanded)).toBe(row.expected);}
 expect(validRectangularColumnPreview({positions:[[0,0,0]],indices:[0,0,0]})).toBe(false);
});

test("authored preview rejects collapsed edit before history and accepts ordinary geometry",async()=>{
 const source=await parseIfc4x3Step(await readFile((process.env.IFC_COLUMN_PREVIEW_FIXTURE ?? resolve(ticket,"🗑️generated/ifc-column-section-before.ifc")),"utf8"));const entity=source.entities.find((e:any)=>e.name==="IFCCOLUMN")!,get=(id:bigint)=>source.entities.find((e:any)=>e.id===id)!,shape=get(declaredField(entity,"REPRESENTATION").value.value),body=get(declaredField(shape,"REPRESENTATIONS").value.value[0].value),solid=get(declaredField(body,"ITEMS").value.value[0].value),target=await inspectExtrusionDepth(source,entity.id,solid.id,{});expect(target?.section).toBeDefined();
 const history=await IfcEditHistory.create(source),before=await writeIfc4x3Step(source),stage=async(_event:any,snapshot:()=>Promise<any>)=>{const geometry=await extractIfc4x3Triangles(await snapshot(),{}),mesh=geometry.artifact?.find((m:any)=>m.productId===entity.id);if(mesh?.entityId!==target!.item||!validRectangularColumnPreview(mesh))throw Error("column.section-unrepresentable");};
 const tiny=beamDimensionsDiff(target!,ifcReal(4),ifcReal(1e-20),ifcReal(.6));await expect(history.executeAsync({mutation:"applyDiff",diff:tiny},history.revision,{},stage)).rejects.toThrow("column.section-unrepresentable");expect(await writeIfc4x3Step(history.snapshot)).toBe(before);
 const good=beamDimensionsDiff(target!,ifcReal(4),ifcReal(.5),ifcReal(.6));await history.executeAsync({mutation:"applyDiff",diff:good},history.revision,{},stage);expect(await writeIfc4x3Step(history.snapshot)).not.toBe(before);
});
