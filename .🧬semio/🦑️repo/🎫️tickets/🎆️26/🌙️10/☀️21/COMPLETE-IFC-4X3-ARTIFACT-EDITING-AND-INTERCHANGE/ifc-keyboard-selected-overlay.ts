/** 🧰 Composes the isolated bounded selected-body publication experiment. */
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {resolve,dirname} from 'node:path';
import {appPath} from './ifc-keyboard-snapshot-overlay.ts';
const root=dirname(appPath),read=(name:string)=>readFileSync(resolve(import.meta.dirname,name),'utf8');
const once=(text:string,before:string,after:string)=>{assert.equal(text.split(before).length,2,before);return text.replace(before,()=>after)};
/** 🪄 Leaves the existing product verification and unsupported fallback intact. */
export function selectedUpdates():Map<string,string>{
 let app=readFileSync(appPath,'utf8');assert.equal(createHash('sha256').update(app).digest('hex'),'f4bfb777a14cf3ec3614e6b440cba003dc7530e8e1dae2b108a3b9a4bb11b0f3');
 app=once(app,'import {visibleVertexCandidates,type KeyboardVertex} from "./keyboard-vertices.ts";','import {visibleVertexCandidates,type KeyboardVertex} from "./keyboard-vertices.ts";\nimport {publishSelectedOwned} from "./selected-owned.ts";');
 const prior=`  const base=selectedPreviewBases.get(owner)?.base??view,meshes=[...base.meshes,...result.meshes],framing=await frameModel(meshes,control),products=await productMeshes(meshes,control);control.signal.throwIfAborted();if(!fresh())throw Error("ifc.selected.stale");
  selectedPreviewBases.set(owner,{base,product:id,edit});owner.placed={...base,...framing,meshes,findings:[...base.findings,...result.findings]};owner.productMeshes=products;selectedPreviewStatus.textContent=locale==="de"?"Körper geladen.":"Body loaded.";modelStatus();scheduleDraw();`;
 const next=`   const base=selectedPreviewBases.get(owner)?.base??view,meshes=[...base.meshes,...result.meshes];
   const owned=owner.hasTextureMaps?'fallback':await publishSelectedOwned({base,meshes:result.meshes,product:id,current:()=>fresh()&&!control.signal.aborted&&!owner.hasTextureMaps,checkpoint:completed=>ifcCheckpoint(control,"prototype-preview",completed,0),commit:(copies,framing,products)=>{selectedPreviewBases.set(owner,{base,product:id,edit});owner.placed={...base,...framing,meshes:copies,textures:undefined,texture:undefined,findings:[...base.findings,...result.findings]};owner.productMeshes=products}});
   control.signal.throwIfAborted();if(owned==='stale'||!fresh()&&owned!=='published')throw Error("ifc.selected.stale");if(owned==='fallback'){const framing=await frameModel(meshes,control),products=await productMeshes(meshes,control);control.signal.throwIfAborted();if(!fresh())throw Error("ifc.selected.stale");selectedPreviewBases.set(owner,{base,product:id,edit});owner.placed={...base,...framing,meshes,findings:[...base.findings,...result.findings]};owner.productMeshes=products}selectedPreviewStatus.textContent=locale==="de"?"Körper geladen.":"Body loaded.";modelStatus();scheduleDraw();`;
 app=once(app,prior,next);const selected=read('ifc-keyboard-selected-owned.ts').replace("'./ifc-keyboard-owned-bucket.ts'","'./owned-bucket.ts'");return new Map([[appPath,app],[resolve(root,'selected-owned.ts'),selected],[resolve(root,'owned-bucket.ts'),read('ifc-keyboard-owned-bucket.ts')]]);
}
