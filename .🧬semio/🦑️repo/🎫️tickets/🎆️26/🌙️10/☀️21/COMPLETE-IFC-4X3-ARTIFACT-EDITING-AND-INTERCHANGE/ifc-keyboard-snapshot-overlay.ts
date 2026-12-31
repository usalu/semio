/** 🧰 Composes guarded virtual snapshot and indexed navigation sources. */
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {resolve} from 'node:path';
const root=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype');
export const appPath=resolve(root,'app.ts');
const read=(name:string)=>readFileSync(resolve(import.meta.dirname,name),'utf8');
const replaceOnce=(text:string,before:string,after:string)=>{assert.equal(text.split(before).length,2,before);return text.replace(before,()=>after)};
/** 🔒 Requires the current app, renderer and keyboard source exact digests. */
export function updates(appPin='6579abe3992c748c3bde49034bd141ae4a3ee4368ee48035053bc67fa49a8a5e'):Map<string,string>{
 for(const [name,sha] of [['app.ts',appPin],['render.ts','ab4c832fc79bd34e31f5cb3483959485f97c95033931e3a59dd1a5081b5cdced'],['keyboard-vertices.ts','219228a71e2a2298763a224dc3b1d5e3005d6d16a34d753538a2ae70dee92785']])assert.equal(createHash('sha256').update(readFileSync(resolve(root,name))).digest('hex'),sha,name);
 const source=readFileSync(appPath,'utf8');let app=replaceOnce(source,'import {visibleVertexCandidates,type KeyboardVertex} from "./keyboard-vertices.ts";','import {type KeyboardVertex} from "./keyboard-vertices.ts";\nimport {snapshotVertices} from "./keyboard-snapshot.ts";');app=replaceOnce(app,'visibleVertexCandidates({...shown,surfaceEdges})','snapshotVertices({...shown,surfaceEdges},valid)');
 let index=read('ifc-keyboard-occlusion-index.ts').replace(/from '[^']*\/render[.]ts'/,"from './render.ts'");let budget=read('ifc-keyboard-budget-vertices.ts').replace(/import \{previewOriginalVertex,type Point,type PreviewFace\} from '[^']*\/render[.]ts';/,"import {snapshotVertex as previewOriginalVertex} from './keyboard-snapshot.ts';\nimport type {Point,PreviewFace} from './render.ts';").replace("'./ifc-keyboard-occlusion-index.ts'","'./occlusion-index.ts'");
 let snapshot=read('ifc-keyboard-snapshot.ts');snapshot=replaceOnce(snapshot,'return r.value}finally',"if(r.value.kind==='ready'){const result=r.value;(globalThis as any).__ifcKeyboardProof=()=>({width:local.width,height:local.height,pixelRatio:local.pixelRatio,faces:faces.map(face=>({points:face.points,opacity:face.paint.opacity,textured:!!face.texture,original:[0,1,2].map(i=>snapshotVertex(face,i))})),result})}return r.value}finally");
 return new Map([[appPath,app],[resolve(root,'occlusion-index.ts'),index],[resolve(root,'budget-vertices.ts'),budget],[resolve(root,'keyboard-snapshot.ts'),snapshot]]);
}
