/** 🎨 Adds bounded projection-time vertex evidence to a virtual renderer. */
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {resolve,dirname} from 'node:path';
import {updates as snapshotUpdates,appPath} from './ifc-keyboard-snapshot-overlay.ts';
const root=dirname(appPath),read=(name:string)=>readFileSync(resolve(import.meta.dirname,name),'utf8');
const once=(text:string,before:string,after:string)=>{assert.equal(text.split(before).length,2,before);return text.replace(before,()=>after)};
/** 🧬 Builds only virtual sources and refuses sectioned provenance. */
export function paintedUpdates(proofHook=false):Map<string,string>{
 const updates=snapshotUpdates('f4bfb777a14cf3ec3614e6b440cba003dc7530e8e1dae2b108a3b9a4bb11b0f3');let render=readFileSync(resolve(root,'render.ts'),'utf8');
 const marker='function rememberOriginal(face:PreviewFace,mesh:IfcTriangleMesh,corners:number):void{sourceMeshes.set(face,mesh);if(corners!==57)sourceCornerMasks.set(face,corners);}';
 render=once(render,marker,marker+`

type PaintedCorner={point:Readonly<Point>;mesh:IfcTriangleMesh;vertexIndex:number};
const paintedCorners=new WeakMap<PreviewFace,readonly PaintedCorner[]>();
/** 🧾 Returns the exact original vertex recorded at projection time. */
export function previewPaintedOriginal(face:PreviewFace,corner:number):PaintedCorner|undefined{return paintedCorners.get(face)?.[corner]}
/** ✅ Distinguishes complete bounded proof from an omitted or sectioned face. */
export function previewPaintedFace(face:PreviewFace):boolean{return paintedCorners.has(face)}
function rememberPainted(face:PreviewFace,mesh:IfcTriangleMesh,proof:Readonly<Point>[]|undefined,indices:number[]):void{if(!proof||indices.length!==3||indices.some(index=>!Number.isSafeInteger(index)||index<0||!proof[index]))return;paintedCorners.set(face,Object.freeze(indices.map(vertexIndex=>Object.freeze({point:proof[vertexIndex]!,mesh,vertexIndex}))));}
`);
 render=once(render,'  let faces: PreviewFace[] = [];','  let faces: PreviewFace[] = [];\n  let paintedRemaining=6144,paintedFaces=0;const paintedColours=new Map<FacePaint,FacePaint>();');
 render=once(render,'    const vertices: Point[] = [];','    const vertices: Point[] = [];\n    const proofCount=mesh.positions.length;let projectedProof:Readonly<Point>[]|undefined=retainSourceVertices&&!section&&proofCount<=paintedRemaining?[]:undefined;if(projectedProof)paintedRemaining-=proofCount;');
 render=once(render,'      const projectedPoint = project(point);',`      let captured:Point|undefined;if(projectedProof){if(projectedProof.length>=proofCount)projectedProof=undefined;else{captured=Object.freeze([...point]) as Point;projectedProof.push(captured)}}
      const projectedValue=project(captured??point);const projectedPoint=captured?Object.freeze([...projectedValue]) as Point:projectedValue;`);
 const original='if (!section) {const face:PreviewFace={ points: [a, b, c], paint: facePaint, target, depth: a[2] + b[2] + c[2], texture, cornerOffset: index };if(retainSourceVertices)rememberOriginal(face,mesh,57);faces.push(face);}';
 render=once(render,original,`if (!section) {const canProve=!!projectedProof&&paintedFaces<2048&&[ia,ib,ic].every(i=>Number.isSafeInteger(i)&&i>=0&&!!projectedProof![i]);let actualPaint=facePaint;if(canProve){let stable=paintedColours.get(facePaint);if(!stable){stable=Object.freeze({...facePaint});paintedColours.set(facePaint,stable)}actualPaint=stable}const face:PreviewFace={ points: [a, b, c], paint: actualPaint, target, depth: a[2] + b[2] + c[2], texture, cornerOffset: index };if(retainSourceVertices){rememberOriginal(face,mesh,57);if(++paintedFaces<=2048)rememberPainted(face,mesh,projectedProof,[ia,ib,ic]);if(previewPaintedFace(face)){Object.freeze(face.points);Object.freeze(face)}}faces.push(face);}`);
 render=once(render,'  if(intermediate) yield* intermediate(faces);','  if(retainSourceVertices&&!section&&faces.length<=2048&&faces.every(previewPaintedFace))Object.freeze(faces);\n  if(intermediate) yield* intermediate(faces);');
 updates.set(resolve(root,'render.ts'),render);
 let snapshot=read('ifc-keyboard-snapshot.ts');snapshot=once(snapshot,"import {previewOriginalVertex,type Point,type PreviewFace} from './render.ts';", "import {previewPaintedFace,previewPaintedOriginal,type Point,type PreviewFace} from './render.ts';");snapshot=once(snapshot,"if(!source||source.points.length!==3)","if(!source||!previewPaintedFace(source)||source.points.length!==3)");snapshot=once(snapshot,'vertex=previewOriginalVertex(source,c)','vertex=previewPaintedOriginal(source,c)?.point');
 if(proofHook)snapshot=once(snapshot,'return r.value}finally',"if(r.value.kind==='ready'){const result=r.value;(globalThis as any).__ifcKeyboardProof=()=>({width:local.width,height:local.height,pixelRatio:local.pixelRatio,faces:faces.map(face=>({points:face.points,opacity:face.paint.opacity,textured:!!face.texture,original:[0,1,2].map(i=>snapshotVertex(face,i))})),result})}return r.value}finally");
 updates.set(resolve(root,'keyboard-snapshot.ts'),snapshot);return updates;
}
