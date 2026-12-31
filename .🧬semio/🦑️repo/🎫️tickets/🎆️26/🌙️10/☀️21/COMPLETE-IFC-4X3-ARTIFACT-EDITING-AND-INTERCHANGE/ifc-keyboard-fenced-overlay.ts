/** 🧷 Experiments with source ownership before a virtual R359 draw. */
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {resolve,dirname} from 'node:path';
import {paintedUpdates} from './ifc-keyboard-painted-overlay.ts';
import {appPath} from './ifc-keyboard-snapshot-overlay.ts';
const root=dirname(appPath);
const once=(text:string,before:string,after:string)=>{assert.equal(text.split(before).length,2,before);return text.replace(before,()=>after)};
/** 🧬 Never grants source proof to a partially sealed or unsupported view. */
export function fencedUpdates(proofHook=false):Map<string,string>{
 const updates=paintedUpdates(proofHook),path=resolve(root,'render.ts');let app=updates.get(appPath)!;
 app=once(app,'type FrameInput={directrix:', 'type FrameInput={edit:object;directrix:');
 app=once(app,'return{directrix:directrixVisible(owner,view,directrixCache)', 'return{edit:editIdentity,directrix:directrixVisible(owner,view,directrixCache)');
 app=once(app,'return !!a&&!!b&&a.directrix===b.directrix', 'return !!a&&!!b&&a.edit===b.edit&&a.directrix===b.directrix');
 const accepted='if (model === current) { updateAcceptedEdits(true); editIdentity = {}; }';assert.equal(app.split(accepted).length,3);app=app.replaceAll(accepted,'if (model === current) { updateAcceptedEdits(true); editIdentity = {}; if(measuring&&snapEnabled)scheduleDraw(); }');updates.set(appPath,app);let render=updates.get(path)!;
 render=once(render,'import type { IfcTriangleMesh } from "../🚪️io/geometry.ts";','import type { IfcTriangleMesh } from "../🚪️io/geometry.ts";\nimport {sealViewSources} from "./source-fence.ts";');
 render=once(render,'  const units = meshes.reduce((count, mesh) => count + mesh.positions.length + mesh.indices.length / 3, 0);','  const sourceAuthorized=!!retainSourceVertices&&!section&&(yield* sealViewSources(frame.view));\n  const units = meshes.reduce((count, mesh) => count + mesh.positions.length + mesh.indices.length / 3, 0);');
 render=once(render,'retainSourceVertices&&!section&&proofCount<=paintedRemaining?[]:undefined','sourceAuthorized&&proofCount<=paintedRemaining?[]:undefined');updates.set(path,render);updates.set(resolve(root,'source-fence.ts'),readFileSync(resolve(import.meta.dirname,'ifc-keyboard-source-fence.ts'),'utf8'));return updates;
}
