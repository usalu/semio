/** 🛠️ Allows bounded Type preview reuse for authored pixel textures. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {dirname,relative,resolve} from "node:path";
import {planar,combinedRotationDemandUpdates} from "./ifc-r405-combined.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export {planar};
const prototype=resolve(dirname(planar),"../../🧪️prototype");
const app=resolve(prototype,"app.ts"),texture=resolve(prototype,"texture.ts");
const hashes=new Map([
 [app,"ad8fb919d7c921830ccb5b0340372f921ea4e43419fec57a2443e142828dba7d"],
 [texture,"fb235e24bc7b281e42c3815a7af2bc702ea31d796dcdfa64f1dce8a4436e83fb"],
]);
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
function replace(text:string,anchor:string,result:string){
 assert.equal(text.split(anchor).length,2,anchor);
 return text.replace(anchor,()=>result);
}

/** 🎨 Keeps cache ownership bound to the exact open model, type and edit revision. */
export async function texturedTypeCacheUpdates(){
 const liveApp=await Bun.file(app).text(),base=hash(liveApp)===hashes.get(app)?new Map<string,string>():(await combinedRotationDemandUpdates()).all;
 const oldApp=base.get(app)??liveApp,oldTexture=base.get(texture)??await Bun.file(texture).text();
 assert.equal(hash(oldApp),hashes.get(app));
 assert.equal(hash(oldTexture),hashes.get(texture));
 const edited=replace(oldTexture,"/** 🧭 Create a viewport-only texture",`/** 📦 Bounds the retained canvas pixels and authored texture corner storage. */
export function canRetainIfcTypeTextures(value:PreviewTextures|undefined):boolean {
 if(value?.refused||value?.transformed)return false;
 let bytes=0;
 for(const layer of value?.textures.values()??[]){
  if(layer.mixed)return false;
  bytes+=layer.image.width*layer.image.height*4+layer.corners.length*64;
  if(bytes>1024*1024)return false;
 }
 return true;
}

/** 🧭 Create a viewport-only texture`);
 let editedApp=replace(oldApp,"import { createIfcTexturePreviewSource","import { canRetainIfcTypeTextures, createIfcTexturePreviewSource");
 editedApp=replace(editedApp,'edit: object; id: string; slot: EntitySlot; view: Preview }>();','edit: object; textureMaps: boolean; id: string; slot: EntitySlot; view: Preview }>();');
 editedApp=replace(editedApp,"if (!current.hasTextureMaps && cached && cached.source === source && cached.edit === edit","if (cached && cached.source === source && cached.edit === edit && cached.textureMaps === textureMaps");
 editedApp=replace(editedApp,'    return;\n  }\n  void operate("previewing", async control => {\n    const fresh',
  '    return;\n  }\n  if(cached)typePreviewCache.delete(current);\n  void operate("previewing", async control => {\n    const fresh');
 editedApp=replace(editedApp,"if (!current.hasTextureMaps && meshes.length && Number.isFinite(view.work)","if (canRetainIfcTypeTextures(texture) && meshes.length && Number.isFinite(view.work)");
 editedApp=replace(editedApp,"typePreviewCache.set(current, { source, edit, id, slot, view });","typePreviewCache.set(current, { source, edit, textureMaps, id, slot, view });");
 return {base,delta:new Map([[texture,edited],[app,editedApp]])};
}

if(import.meta.main){
 const {base,delta}=await texturedTypeCacheUpdates();
 const plan=[...delta].map(([file,source])=>({file:relative(process.cwd(),file),before:hashes.get(file)!,after:hash(source),bytes:Buffer.byteLength(source)}));
 await standaloneReleaseCommand({app,html:resolve(prototype,"index.html"),build:resolve(prototype,"build.ts"),
  scope:"ifc-standalone-textured-type-cache",updates:new Map([...base,...delta]),plan,planFile:"ifc-standalone-r406-plan.json"});
}
