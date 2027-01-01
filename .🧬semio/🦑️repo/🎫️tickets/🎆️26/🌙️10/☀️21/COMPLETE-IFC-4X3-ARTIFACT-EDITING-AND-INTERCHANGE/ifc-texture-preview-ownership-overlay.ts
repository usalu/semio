/** 🎨 Threads the batched authored-texture proof into the ordinary preview entry points. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname,resolve } from "node:path";
import { updates as release } from "./ifc-standalone-r367-portable.ts";
import { sourceFile,textureIdentitySource } from "./ifc-texture-identity-overlay.ts";
import { renderSourcePath,textureRepeatRendererSource } from "./ifc-texture-repeat-render-overlay.ts";
import { appPath } from "./ifc-keyboard-snapshot-overlay.ts";
import { standaloneReleaseCommand } from "./ifc-standalone-release-command.ts";

function once(text:string,before:string,after:string):string{
 assert.equal(text.split(before).length,2,before);
 return text.replace(before,()=>after);
}
const prototype=dirname(appPath), texturePath=resolve(prototype,"texture.ts");
const sourceOwner=`
function texturePreviewSource(original:Blob,control:OperationControl,history?:IfcEditHistory,known?:string,changedRecords?:ReadonlySet<bigint>):TexturePreviewSource{
 return {changedRecords,read:async()=>{
  const limit=4*1024*1024;
  if(original.size>limit)return;
  const text=known??await readIfcUtf8(original.stream(),original.size,control);
  if(!history?.canUndo)return text;
  const plan=await planIfc4x3SourceHistory(history,control);
  if(!plan)return;
  const edits=await inspectIfc4x3Source(text,plan,control,validateSourceScalar);
  const patched=edits&&await spliceIfc4x3SourceBlob(original,text,edits,control);
  if(patched&&patched.size<=limit)return readIfcUtf8(patched.stream(),patched.size,control);
 }};
}

`;

/** 🧩 Composes the scoped texture route over an exact preview source map. */
export function texturePreviewUpdates(base:ReadonlyMap<string,string>=release):Map<string,string>{
 const updates=new Map(base);
 for(const [file,text] of [[sourceFile,textureIdentitySource()], [renderSourcePath,textureRepeatRendererSource()]]){
  assert.ok(!updates.has(file!),file);
  updates.set(file!,text!);
 }
 let texture=updates.get(texturePath)??readFileSync(texturePath,"utf8");
 texture=once(texture,"composeIfc4x3TextureFromGraph, type IfcDirectTexturePayload","composeIfc4x3TextureFromGraph, makeIfcTextureSourceComposer, type IfcDirectTexturePayload");
 texture=once(texture,"export type PreviewTextures = {","export type TexturePreviewSource = { read: () => Promise<string | undefined>; changedRecords?: ReadonlySet<bigint> };\n\nexport type PreviewTextures = {");
 texture=once(texture,"  const corners: ViewTexture[\"corners\"] = [];","  const corners: ViewTexture[\"corners\"] = [];\n  const extent = payload.repeatBoth ? 64 : 1;");
 texture=once(texture,"u < 0 || u > 1 || v < 0 || v > 1","!Number.isFinite(u) || !Number.isFinite(v) || u < 0 || u > extent || v < 0 || v > extent");
 texture=once(texture,"  return { image, corners };","  return { image, corners, ...payload.repeatBoth ? { repeatBoth: true as const } : {} };");
 texture=once(texture,"meshes: IfcTriangleMesh[], control: IfcIoControl): Promise<PreviewTextures>","meshes: IfcTriangleMesh[], control: IfcIoControl, source?: TexturePreviewSource): Promise<PreviewTextures>");
 texture=once(texture,"  let remainingBytes = 32 * 1024 * 1024, remainingCorners = 1_000_000;",
  "  const maps = discovery.artifact ?? [];\n  const sourceCompose = source ? await makeIfcTextureSourceComposer(graph, maps.flatMap(row=>row.mapId===undefined?[]:[row.mapId]), source.read, control, true, source.changedRecords) : undefined;\n  let remainingBytes = 32 * 1024 * 1024, remainingCorners = 1_000_000;");
 texture=once(texture,"for (const { itemId, mapId } of discovery.artifact ?? [])","for (const { itemId, mapId } of maps)");
 texture=once(texture,"const outcome = await composeIfc4x3TextureFromGraph(graph, itemId, mapId, control);",
  "const outcome = sourceCompose ? await sourceCompose(itemId,mapId,control) : await composeIfc4x3TextureFromGraph(graph, itemId, mapId, control);");
 updates.set(texturePath,texture);
 let app=updates.get(appPath)!;
 app=once(app,'prepareTextures, type PreviewTextures } from "./texture.ts";','prepareTextures, type PreviewTextures, type TexturePreviewSource } from "./texture.ts";');
 app=once(app,"async function preparePlacedPreview(snapshot: IfcSnapshot, textured: boolean, control: OperationControl, maxWork?: number) {",
  sourceOwner+"async function preparePlacedPreview(snapshot: IfcSnapshot, textured: boolean, control: OperationControl, maxWork?: number, textureSource?: TexturePreviewSource) {");
 app=once(app,"finishPlacedPreview(snapshot,await extractIfc4x3Triangles(snapshot,geometryControl),textured,control);",
  "finishPlacedPreview(snapshot,await extractIfc4x3Triangles(snapshot,geometryControl),textured,control,textureSource);");
 app=once(app,"textured:boolean,control:OperationControl) {\n  const meshes = geometry.artifact ?? [];",
  "textured:boolean,control:OperationControl,textureSource?:TexturePreviewSource) {\n  const meshes = geometry.artifact ?? [];");
 app=once(app,"textured ? await prepareTextures(snapshot, meshes, control) : undefined;",
  "textured ? await prepareTextures(snapshot, meshes, control,textureSource) : undefined;");
 app=once(app,"    let {view:placed,products}=prepared\n      ? await finishPlacedPreview(snapshot,prepared.geometry,hasTextureMaps,previewControl)\n      : await preparePlacedPreview(snapshot,hasTextureMaps,previewControl);",
  "    const textureSource=texturePreviewSource(original,previewControl,history,text);\n    let {view:placed,products}=prepared\n      ? await finishPlacedPreview(snapshot,prepared.geometry,hasTextureMaps,previewControl,textureSource)\n      : await preparePlacedPreview(snapshot,hasTextureMaps,previewControl,undefined,textureSource);");
 app=once(app,"await finishPlacedPreview(snapshot,candidate.geometry,hasTextureMaps,previewControl)","await finishPlacedPreview(snapshot,candidate.geometry,hasTextureMaps,previewControl,{read:async()=>restoredText})");
 app=once(app,"await preparePlacedPreview(snapshot, current.hasTextureMaps, control, maxWork);",
  "await preparePlacedPreview(snapshot, current.hasTextureMaps, control, maxWork,texturePreviewSource(current.original,control,retainedHistory));");
 app=once(app,"const texture = current.hasTextureMaps ? await prepareTextures(snapshot, meshes, control) : undefined;",
  "const texture = current.hasTextureMaps ? await prepareTextures(snapshot, meshes, control,texturePreviewSource(current.original,control,source.history)) : undefined;");
 app=once(app,"const preview = needsPreview ? await preparePlacedPreview(source, structure?.hasTextureMaps ?? current.hasTextureMaps, control, openingWork) : undefined;","const textured = structure?.hasTextureMaps ?? current.hasTextureMaps;\n    const textureSource=needsPreview&&textured?texturePreviewSource(current.original,control,current.source.history,undefined,new Set([\n      ...(event.diff.entities?.modified??[]).map(row=>row.id),...changedEntities.map(row=>row.entity.id),\n    ])):undefined;\n    const preview = needsPreview ? await preparePlacedPreview(source, textured, control, openingWork,textureSource) : undefined;");
 updates.set(appPath,app);
 return updates;
}

if(import.meta.main)await standaloneReleaseCommand({app:appPath,html:resolve(prototype,"index.html"),build:resolve(prototype,"build.ts"),
 scope:"ifc-owned-texture-preview-experiment",updates:texturePreviewUpdates(),plan:[],planFile:"ifc-standalone-r968-plan.json"});
