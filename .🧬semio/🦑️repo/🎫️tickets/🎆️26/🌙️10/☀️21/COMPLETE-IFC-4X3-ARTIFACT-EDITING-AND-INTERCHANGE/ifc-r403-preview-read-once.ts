/** 🧰 Shares one native STEP read within each preview operation. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {dirname,relative,resolve} from "node:path";
import {planar} from "./ifc-r402-combined.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export {planar};
const root=resolve(dirname(planar),"../../🧪️prototype");
const app=resolve(root,"app.ts"),texture=resolve(root,"texture.ts"),edits=resolve(root,"source-edits.ts");
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
function replace(text:string,anchor:string,result:string){
 assert.equal(text.split(anchor).length,2,anchor);
 return text.replace(anchor,()=>result);
}

/** 🎞️ Creates revision-local lazy sharing for proof and texture consumers. */
export async function previewReadUpdates(){
 const [oldApp,oldTexture,oldEdits]=await Promise.all([app,texture,edits].map(file=>Bun.file(file).text()));
 assert.equal(hash(oldApp),"22c8b55a2efa412fc57b0522d1a4bcf631faea70d8b1564280449607fd9d15a3");
 assert.equal(hash(oldEdits),"d35b292b20c27fdb02c563d00aef62c6eccd6a831ca2fe56dfe5111493c61c36");
 const type="export type TexturePreviewSource = { read: () => Promise<string | undefined>; changedRecords?: ReadonlySet<bigint> };";
 const editedTexture=replace(oldTexture,type,type+`

/** 🧷 Shares a lazy native STEP read for consumers of one preview operation. */
export function createIfcTexturePreviewSource(read:TexturePreviewSource["read"],changedRecords?:ReadonlySet<bigint>):TexturePreviewSource {
 let pending:Promise<string|undefined>|undefined;
 return {changedRecords,read:()=>pending??=Promise.resolve().then(read)};
}
`.trimEnd());
 let editedApp=replace(oldApp,"import { prepareTextures, type PreviewTextures","import { createIfcTexturePreviewSource, prepareTextures, type PreviewTextures");
 editedApp=replace(editedApp," return {changedRecords,read:async()=>{"," return createIfcTexturePreviewSource(async()=>{");
 editedApp=replace(editedApp,"\n }};\n}\n\nasync function preparePlacedPreview","\n },changedRecords);\n}\n\nasync function preparePlacedPreview");
 const typeRead=editedApp.indexOf("const raw=await texturePreviewSource(current.original,control,source.history).read();");
 assert.ok(typeRead>0);
 const typeGuard=editedApp.lastIndexOf("    if(snapshot.entities.length<=",typeRead);
 assert.ok(typeGuard>0);
 editedApp=editedApp.slice(0,typeGuard)+"    const textureSource=texturePreviewSource(current.original,control,source.history);\n"+editedApp.slice(typeGuard);
 editedApp=replace(editedApp,"const raw=await texturePreviewSource(current.original,control,source.history).read();","const raw=await textureSource.read();");
 editedApp=replace(editedApp,"prepareTextures(snapshot, meshes, control,texturePreviewSource(current.original,control,source.history))","prepareTextures(snapshot, meshes, control,textureSource)");
 editedApp=replace(editedApp,"spliceIfc4x3SourceBlob } from", "spliceIfc4x3SourceBlob, type IfcCandidateSource } from");
 editedApp=replace(editedApp,"changedRecords?:ReadonlySet<bigint>):TexturePreviewSource","changedRecords?:ReadonlySet<bigint>,pending?:IfcCandidateSource):TexturePreviewSource");
 editedApp=replace(editedApp,"  if(!history?.canUndo)return text;\n  const plan=await planIfc4x3SourceHistory(history,control);",
  "  if(!history)return pending?undefined:text;\n  if(!history.canUndo&&!pending)return text;\n  const plan=await planIfc4x3SourceHistory(history,control,pending);");
 editedApp=replace(editedApp,"function stageEdit(current: Model, control: OperationControl, focus:","function stageEdit(current: Model, control: OperationControl, history:IfcEditHistory, focus:");
 assert.equal([...editedApp.matchAll(/stageEdit\(current, ?control/g)].length,18);
 editedApp=editedApp.replace(/stageEdit\(current,( ?)control/g,"stageEdit(current,$1control,$1history");
 editedApp=replace(editedApp,"const textureSource=needsPreview&&textured?texturePreviewSource(current.original,control,current.source.history,undefined,new Set([",
  "const textureSource=needsPreview?texturePreviewSource(current.original,control,history,undefined,new Set([");
 editedApp=replace(editedApp,"...changedEntities.map(row=>row.entity.id),\n    ])):undefined;",
  "...changedEntities.map(row=>row.entity.id),\n    ]),{event,snapshot:source}):undefined;");

 let editedEdits=replace(oldEdits,"import type { IfcEditHistory }","import type { IfcEditEvent, IfcEditHistory }");
 editedEdits=replace(editedEdits,"import type { IfcEntity, IfcValue }","import type { IfcEntity, IfcSnapshot, IfcValue }");
 editedEdits=replace(editedEdits,"/** 📜 Derive the applied lane from the acknowledged local journal, including undo and redo. */",
  "export type IfcCandidateSource = {event:IfcEditEvent;snapshot:IfcSnapshot};\n\n/** 📜 Derives exact source spans for the committed or prepared edit revision. */");
 editedEdits=replace(editedEdits,"planIfc4x3SourceHistory(history: IfcEditHistory, control: IfcIoControl)",
  "planIfc4x3SourceHistory(history: IfcEditHistory, control: IfcIoControl, pending?:IfcCandidateSource)");
 editedEdits=replace(editedEdits,"  const revision = history.revision;\n  const events =", "  const revision = history.revision;\n  if(pending&&pending.event.revision!==revision+1)return;\n  const events =");
 editedEdits=replace(editedEdits,"  const active: typeof events[number][] = [];","  if(pending)events.push(pending.event);\n  const active: typeof events[number][] = [];");
 editedEdits=replace(editedEdits,"  const snapshot = await history.readSnapshot(", "  const snapshot = pending?.snapshot ?? await history.readSnapshot(");
 editedEdits=replace(editedEdits,'| "coordinates" | "references"', '| "coordinates" | "references" | "placement-reference"');
 editedEdits=replace(editedEdits,'  if (value.kind !== "aggregate" || !value.value.length) return;',
  '  if (value.kind === "reference") return "placement-reference";\n  if (value.kind !== "aggregate" || !value.value.length) return;');
 editedEdits=replace(editedEdits,'quantityLength = false): Promise<boolean>',
  'quantityLength = false, placementSlot?:number): Promise<boolean>');
 editedEdits=replace(editedEdits,'} else if (!kind || kind !== replacementKind) return false;',
  '} else if (!kind || kind !== replacementKind || kind==="placement-reference"&&slot!==placementSlot) return false;');
 editedEdits=replace(editedEdits,'    const seenAdded = new Set<bigint>();',
  '    const seenAdded = new Set<bigint>(), placementTargets=new Map<bigint,string>();');
 editedEdits=replace(editedEdits,'      seenAdded.add(entity.id);',
  '      seenAdded.add(entity.id);\n      if(entity.name==="IFCCARTESIANPOINT"||entity.name==="IFCAXIS2PLACEMENT3D")placementTargets.set(entity.id,entity.name);');
 editedEdits=replace(editedEdits,'        if (!await inspectArguments(reader, slots, output, requested.typedPropertySlots?.get(id), expected, validateScalar, unsetRetypes.get(requested)?.get(id), captureEqual, sectionStation, quantityLength)) return;',
  `        const placement=name==="IFCLOCALPLACEMENT"?{slot:1,target:"IFCAXIS2PLACEMENT3D"}:
          name==="IFCAXIS2PLACEMENT3D"?{slot:0,target:"IFCCARTESIANPOINT"}:undefined;
        const reference=placement&&slots.get(placement.slot);
        const placementSlot=placement&&reference?.kind==="reference"&&placementTargets.get(reference.value)===placement.target?placement.slot:undefined;
        if (!await inspectArguments(reader, slots, output, requested.typedPropertySlots?.get(id), expected, validateScalar, unsetRetypes.get(requested)?.get(id), captureEqual, sectionStation, quantityLength, placementSlot)) return;`);
 return {before:new Map([[texture,oldTexture],[edits,oldEdits],[app,oldApp]]),delta:new Map([[texture,editedTexture],[edits,editedEdits],[app,editedApp]])};
}

if(import.meta.main){
 const {before,delta}=await previewReadUpdates();
 const plan=[...delta].map(([file,source])=>({file:relative(process.cwd(),file),before:hash(before.get(file)!),
  after:hash(source),bytes:Buffer.byteLength(source)}));
 await standaloneReleaseCommand({app,html:resolve(root,"index.html"),build:resolve(root,"build.ts"),
  scope:"ifc-standalone-lazy-preview-source",updates:delta,plan,planFile:"ifc-standalone-r403-plan.json"});
}
