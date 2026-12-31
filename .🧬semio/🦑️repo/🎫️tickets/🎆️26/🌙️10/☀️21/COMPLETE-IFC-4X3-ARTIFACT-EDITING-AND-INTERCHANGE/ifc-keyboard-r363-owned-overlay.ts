/** 🧰 Composes the owned empty-base handoff over exact R363 visibility logic. */
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {resolve,dirname} from 'node:path';
import {updates as r362} from './ifc-standalone-r363-portable.ts';
import {appPath} from './ifc-keyboard-snapshot-overlay.ts';
const root=dirname(appPath),read=(name:string)=>readFileSync(resolve(import.meta.dirname,name),'utf8'),sha=(text:string)=>createHash('sha256').update(text).digest('hex');
const once=(text:string,before:string,after:string)=>{assert.equal(text.split(before).length,2,before);return text.replace(before,()=>after)};
/** 🔒 Keeps hidden/nonempty publication unchanged and requires session revision equality. */
export function r363OwnedUpdates():Map<string,string>{
 assert.equal(sha(read('🗑️generated/ifc-standalone-r363-plan.json')),'f84c2b467e229839974cf29262505bd86d22f723dd3e6da5bc3cd691b1a819e8');let app=r362.get(appPath)!;assert.equal(sha(app),'5f60816d8951c4a83e4297f72a02bf66e901ff34406b4509580a0d852682c985');
 app=once(app,'import {visibleVertexCandidates,type KeyboardVertex} from "./keyboard-vertices.ts";','import {visibleVertexCandidates,type KeyboardVertex} from "./keyboard-vertices.ts";\nimport {publishSelectedOwned} from "./selected-owned.ts";');
 const prior=`  const base = selectedPreviewBases.get(owner)?.base ?? view;
  const meshes = [...base.meshes, ...result.meshes];
  const framing = await frameModel(meshes, control);
  const products = await productMeshes(meshes, control);
  const placed = { ...base, ...framing, meshes, findings: [...base.findings, ...result.findings] };
  const filtered = visibility && await applyModelVisibility(placed, products, owner.entities, visibility.hidden, control);
  const nextVisibility = visibility && { hidden: visibility.hidden, view: filtered?.view ?? placed };
  control.signal.throwIfAborted();
  if(!fresh())throw Error("ifc.selected.stale");
  selectedPreviewBases.set(owner, { base, product: id, edit });
  owner.placed = placed;
  owner.productMeshes = products;
  owner.visibility = nextVisibility;
  selectedPreviewStatus.textContent = locale === "de" ? "Körper geladen." : "Body loaded.";
  modelStatus();
  scheduleDraw();`;
 const next=`  const base = selectedPreviewBases.get(owner)?.base ?? view;
  const meshes = [...base.meshes, ...result.meshes];
  const revision=source.session.revision;
  const owned=visibility||owner.hasTextureMaps||!revision?'fallback':await publishSelectedOwned({base,meshes:result.meshes,product:id,current:()=>fresh()&&!control.signal.aborted&&!owner.hasTextureMaps&&source.session.revision===revision,checkpoint:completed=>ifcCheckpoint(control,"prototype-preview",completed,0),commit:(copies,framing,products)=>{selectedPreviewBases.set(owner,{base,product:id,edit});owner.placed={...base,...framing,meshes:copies,textures:undefined,texture:undefined,findings:[...base.findings,...result.findings]};owner.productMeshes=products;owner.visibility=undefined}});
  control.signal.throwIfAborted();
  if(owned==='stale'||!fresh()&&owned!=='published')throw Error("ifc.selected.stale");
  if(owned==='fallback'){
   const framing = await frameModel(meshes, control);
   const products = await productMeshes(meshes, control);
   const placed = { ...base, ...framing, meshes, findings: [...base.findings, ...result.findings] };
   const filtered = visibility && await applyModelVisibility(placed, products, owner.entities, visibility.hidden, control);
   const nextVisibility = visibility && { hidden: visibility.hidden, view: filtered?.view ?? placed };
   control.signal.throwIfAborted();
   if(!fresh())throw Error("ifc.selected.stale");
   selectedPreviewBases.set(owner, { base, product: id, edit });
   owner.placed = placed;
   owner.productMeshes = products;
   owner.visibility = nextVisibility;
  }
  selectedPreviewStatus.textContent = locale === "de" ? "Körper geladen." : "Body loaded.";
  modelStatus();
  scheduleDraw();`;
 app=once(app,prior,next);const selected=read('ifc-keyboard-selected-owned.ts').replace("'./ifc-keyboard-owned-bucket.ts'","'./owned-bucket.ts'");return new Map([[appPath,app],[resolve(root,'selected-owned.ts'),selected],[resolve(root,'owned-bucket.ts'),read('ifc-keyboard-owned-bucket.ts')]]);
}
