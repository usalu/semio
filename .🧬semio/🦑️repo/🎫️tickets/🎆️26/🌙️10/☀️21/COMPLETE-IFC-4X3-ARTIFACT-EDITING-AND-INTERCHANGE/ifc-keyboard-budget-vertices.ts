/** ⚖️ Budgeted conservative ticket-only keyboard vertex discovery. */
import {previewOriginalVertex,type Point,type PreviewFace} from '../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/render.ts';
import {OcclusionIndex} from './ifc-keyboard-occlusion-index.ts';
type SnapFrame={faces:readonly PreviewFace[];width:number;height:number;pixelRatio:number;wireframe?:boolean;surfaceEdges:boolean};
function* boundedSnap(frame:SnapFrame,occlusion:OcclusionIndex,faceIndex:number,x:number,y:number,limit=2048):Generator<void,{kind:'hit';point:Point}|{kind:'none'|'limited'}>{
 if(frame.wireframe||frame.surfaceEdges||!Number.isFinite(x)||!Number.isFinite(y)||!Number.isFinite(frame.pixelRatio)||!(frame.pixelRatio>0)||!Number.isSafeInteger(limit)||limit<1)return {kind:'none'};
 const face=frame.faces[faceIndex];if(!face||face.texture||face.paint.opacity!==1)return {kind:'none'};
 const radius=10*frame.pixelRatio,near:{point:Readonly<Point>;screen:Point;distance:number}[]=[];
 for(let corner=0;corner<3;corner++){const point=previewOriginalVertex(face,corner),screen=face.points[corner]!;if(!point||!point.every(Number.isFinite)||!screen.every(Number.isFinite)||screen[0]<0||screen[0]>=frame.width||screen[1]<0||screen[1]>=frame.height)continue;const distance=Math.hypot(screen[0]-x,screen[1]-y);if(distance<=radius)near.push({point,screen,distance});}
 near.sort((a,b)=>a.distance-b.distance);let visited=0;
 const edge=(a:Point,b:Point,x:number,y:number)=>(b[0]-a[0])*(y-a[1])-(b[1]-a[1])*(x-a[0]);
 const segmentDistance=(a:Point,b:Point,x:number,y:number)=>{const dx=b[0]-a[0],dy=b[1]-a[1],size=dx*dx+dy*dy;if(!Number.isFinite(size))return 0;if(size===0)return Math.hypot(x-a[0],y-a[1]);const along=((x-a[0])*dx+(y-a[1])*dy)/size;if(!Number.isFinite(along))return 0;const t=Math.max(0,Math.min(1,along)),distance=Math.hypot(x-a[0]-t*dx,y-a[1]-t*dy);return Number.isFinite(distance)?distance:0;};
 for(const candidate of near){const [sx,sy]=candidate.screen;
  for(const index of occlusion.potential(sx,sy)){if(++visited>Math.min(limit,2048))return {kind:'limited'};yield;const other=frame.faces[index];if(!other||other.paint.opacity===0)continue;const [a,b,c]=other.points;if(!a.every(Number.isFinite)||!b.every(Number.isFinite)||!c.every(Number.isFinite))return {kind:'none'};
   if(sx<Math.min(a[0],b[0],c[0])-1||sx>Math.max(a[0],b[0],c[0])+1||sy<Math.min(a[1],b[1],c[1])-1||sy>Math.max(a[1],b[1],c[1])+1)continue;
   const area=edge(a,b,c[0],c[1]);if(!Number.isFinite(area)||Math.abs(area)<1e-6)break;const ab=edge(a,b,sx,sy),bc=edge(b,c,sx,sy),ca=edge(c,a,sx,sy);if(!Number.isFinite(ab)||!Number.isFinite(bc)||!Number.isFinite(ca))break;const sign=Math.sign(area),inside=sign*ab>=0&&sign*bc>=0&&sign*ca>=0;if(!inside){if(Math.min(segmentDistance(a,b,sx,sy),segmentDistance(b,c,sx,sy),segmentDistance(c,a,sx,sy))<=1)break;continue;}if(other.texture||other.paint.opacity!==1)break;for(let i=0;i<3;i++){const point=previewOriginalVertex(other,i);if(point&&point.every((v,k)=>v===candidate.point[k]))return {kind:'hit',point:[...candidate.point] as Point};}break;
  }
 }
 return {kind:'none'};
}
export type BudgetVertex={point:Point;screen:Point};
export type BudgetResult={kind:'ready';vertices:BudgetVertex[]}|{kind:'limited'|'unavailable';vertices:[]};
/** 🧭 Counts bounded build, corner and possible-blocker work, refusing partial lists. */
export function* budgetVertices(frame:SnapFrame,current:()=>boolean,limit=65536):Generator<void,BudgetResult>{
 if(frame.wireframe||frame.surfaceEdges||!Number.isFinite(frame.pixelRatio)||frame.pixelRatio<=0||!current())return {kind:'unavailable',vertices:[]};if(!Number.isSafeInteger(limit)||limit<1||frame.faces.length>2048)return {kind:'limited',vertices:[]};let work=0;const max=Math.min(limit,65536),build=OcclusionIndex.build(frame);let index:OcclusionIndex|undefined;
 try{let r=build.next();while(!r.done){if(!current())return {kind:'unavailable',vertices:[]};if(++work>max)return {kind:'limited',vertices:[]};yield;if(!current())return {kind:'unavailable',vertices:[]};r=build.next()}index=r.value}finally{build.return(undefined)}if(!index||!index.matches(frame)||!current())return {kind:'unavailable',vertices:[]};
 const result:BudgetVertex[]=[],seen=new Set<string>();
 for(let f=0;f<frame.faces.length;f++){const face=frame.faces[f]!;for(let corner=0;corner<3;corner++){if(!current()||!index.matches(frame))return {kind:'unavailable',vertices:[]};if(++work>max)return {kind:'limited',vertices:[]};yield;if(!current()||!index.matches(frame))return {kind:'unavailable',vertices:[]};const point=previewOriginalVertex(face,corner),screen=face.points[corner];if(!point||!screen||!point.every(Number.isFinite)||!screen.every(Number.isFinite)||screen[0]<0||screen[0]>=frame.width||screen[1]<0||screen[1]>=frame.height)continue;const key=JSON.stringify(point);if(seen.has(key))continue;const snap=boundedSnap(frame,index,f,screen[0],screen[1]);let outcome:ReturnType<typeof snap.next>;try{outcome=snap.next();while(!outcome.done){if(!current()||!index.matches(frame))return {kind:'unavailable',vertices:[]};if(++work>max)return {kind:'limited',vertices:[]};yield;if(!current()||!index.matches(frame))return {kind:'unavailable',vertices:[]};outcome=snap.next()}}finally{snap.return({kind:'none'})}if(outcome.value.kind==='limited')return {kind:'limited',vertices:[]};if(outcome.value.kind!=='hit'||!outcome.value.point.every((v,i)=>v===point[i]))continue;seen.add(key);result.push({point:[...point] as Point,screen:[...screen] as Point});if(result.length>128)return {kind:'limited',vertices:[]}}}
 result.sort((a,b)=>a.screen[1]-b.screen[1]||a.screen[0]-b.screen[0]||a.screen[2]-b.screen[2]);return {kind:'ready',vertices:result};
}
