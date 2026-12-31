/** 🧲 Ticket-only indexed keyboard enumeration with original work accounting. */
import {previewOriginalVertex,type Point,type PreviewFace} from '../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/render.ts';
import {OcclusionIndex,indexedSnapSteps} from './ifc-keyboard-occlusion-index.ts';
type Frame={faces:readonly PreviewFace[];width:number;height:number;pixelRatio:number;wireframe?:boolean;surfaceEdges:boolean};
export type KeyboardVertex={point:Point;screen:Point};
export type KeyboardVertices={kind:'ready';vertices:KeyboardVertex[]}|{kind:'limited'|'unavailable';vertices:[]};
/** 🪟 Reuses the pointer snap occlusion proof for each source-corner candidate. */
export function* candidateIndexed(frame:Frame,occlusion:OcclusionIndex,limit=65536):Generator<void,KeyboardVertices>{
 if(!occlusion.matches(frame))return {kind:'unavailable',vertices:[]};if(frame.wireframe||frame.surfaceEdges||!Number.isFinite(frame.pixelRatio)||frame.pixelRatio<=0)return {kind:'unavailable',vertices:[]};if(!Number.isSafeInteger(limit)||limit<1||frame.faces.length>2048)return {kind:'limited',vertices:[]};
 const result:KeyboardVertex[]=[],seen=new Set<string>();let work=0;
 for(let index=0;index<frame.faces.length;index++){const face=frame.faces[index]!;for(let corner=0;corner<3;corner++){if(++work>Math.min(limit,65536))return {kind:'limited',vertices:[]};yield;const point=previewOriginalVertex(face,corner),screen=face.points[corner];if(!point||!screen||!point.every(Number.isFinite)||!screen.every(Number.isFinite)||screen[0]<0||screen[0]>=frame.width||screen[1]<0||screen[1]>=frame.height)continue;const key=JSON.stringify(point);if(seen.has(key))continue;const g=indexedSnapSteps(frame,occlusion,index,screen[0],screen[1]);let r=g.next();while(!r.done){if(++work>Math.min(limit,65536)){g.return(undefined);return {kind:'limited',vertices:[]};}yield;r=g.next();}if(!r.value||!r.value.every((v,i)=>v===point[i]))continue;seen.add(key);result.push({point:[...point] as Point,screen:[...screen] as Point});if(result.length>128)return {kind:'limited',vertices:[]};}}
 result.sort((a,b)=>a.screen[1]-b.screen[1]||a.screen[0]-b.screen[0]||a.screen[2]-b.screen[2]);return {kind:'ready',vertices:result};
}
