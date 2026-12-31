/** 🧮 Conservative, immutable-frame ticket prototype for snap occlusion. */
import {previewOriginalMesh,previewOriginalVertex,type Point,type PreviewFace} from '../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/render.ts';
type SnapFrame={faces:readonly PreviewFace[];width:number;height:number;pixelRatio:number;wireframe?:boolean;surfaceEdges:boolean};
/** 🧊 Retains frozen projected face geometry in bounded expanded bins. */
export class OcclusionIndex {
 readonly #faces:readonly PreviewFace[];readonly #width:number;readonly #height:number;readonly #ratio:number;readonly #cols:number;readonly #rows:number;readonly #bins:Map<number,Set<number>>=new Map();readonly #wide=new Set<number>();readonly #orderedBins=new Map<number,number[]>();readonly #orderedWide:number[]=[];
 private constructor(frame:SnapFrame){this.#faces=frame.faces;this.#width=frame.width;this.#height=frame.height;this.#ratio=frame.pixelRatio;this.#cols=Math.max(1,Math.min(64,Math.ceil(frame.width/(32*frame.pixelRatio))));this.#rows=Math.max(1,Math.min(64,Math.ceil(frame.height/(32*frame.pixelRatio))));}
 #col(x:number){return Math.max(0,Math.min(this.#cols-1,Math.floor((x/this.#width)*this.#cols)))}
 #row(y:number){return Math.max(0,Math.min(this.#rows-1,Math.floor((y/this.#height)*this.#rows)))}
 /** 🧱 Builds at most sixteen bin entries per face, yielding once per face. */
 static *build(frame:SnapFrame):Generator<void,OcclusionIndex|undefined>{
  if(!Object.isFrozen(frame)||!Object.isFrozen(frame.faces)||!Number.isFinite(frame.width)||!(frame.width>0)||!Number.isFinite(frame.height)||!(frame.height>0)||!Number.isFinite(frame.pixelRatio)||!(frame.pixelRatio>0)||frame.faces.length>2048)return;
  const out=new OcclusionIndex(frame);
  for(let i=0;i<frame.faces.length;i++){yield;const face=frame.faces[i];if(!face)continue;if(!Object.isFrozen(face)||!Object.isFrozen(face.paint)||!Object.isFrozen(face.points)||face.points.length!==3||!face.points.every(p=>Array.isArray(p)&&p.length===3&&Object.isFrozen(p)))return;const mesh=previewOriginalMesh(face);if(mesh&&(!Object.isFrozen(mesh)||!Object.isFrozen(mesh.positions)||!Object.isFrozen(mesh.indices)||[0,1,2].some(c=>{const v=previewOriginalVertex(face,c);return !!v&&!Object.isFrozen(v)})))return;if(face.paint.opacity===0)continue;const [a,b,c]=face.points;if(!a.every(Number.isFinite)||!b.every(Number.isFinite)||!c.every(Number.isFinite)){out.#wide.add(i);out.#orderedWide.push(i);continue;}const l=Math.min(a[0],b[0],c[0])-1,r=Math.max(a[0],b[0],c[0])+1,t=Math.min(a[1],b[1],c[1])-1,bottom=Math.max(a[1],b[1],c[1])+1;if(r<0||bottom<0||l>=frame.width||t>=frame.height)continue;const x0=out.#col(l),x1=out.#col(r),y0=out.#row(t),y1=out.#row(bottom);if((x1-x0+1)*(y1-y0+1)>16){out.#wide.add(i);out.#orderedWide.push(i);continue;}for(let y=y0;y<=y1;y++)for(let x=x0;x<=x1;x++){const k=y*out.#cols+x;let bin=out.#bins.get(k);if(!bin){bin=new Set();out.#bins.set(k,bin)}bin.add(i);let ordered=out.#orderedBins.get(k);if(!ordered){ordered=[];out.#orderedBins.set(k,ordered)}ordered.push(i)}}return out;
 }
 /** 🔒 Refuses use with a different frame projection or viewport. */
 matches(frame:SnapFrame){return frame.faces===this.#faces&&frame.width===this.#width&&frame.height===this.#height&&frame.pixelRatio===this.#ratio}
 /** 🧵 Streams possible blockers in the exact reverse painter order. */
 *potential(x:number,y:number):Generator<number>{
  if(!(x>=0&&x<this.#width&&y>=0&&y<this.#height))return;
  const local=this.#orderedBins.get(this.#row(y)*this.#cols+this.#col(x))??[],wide=this.#orderedWide;let a=local.length-1,b=wide.length-1;while(a>=0&&b>=0){if(local[a]!>wide[b]!)yield local[a--]!;else yield wide[b--]!}while(a>=0)yield local[a--]!;while(b>=0)yield wide[b--]!;
 }
 /** 🔍 Includes every potentially relevant or exceptional face. */
 mayContain(index:number,x:number,y:number){return this.#wide.has(index)||!!this.#bins.get(this.#row(y)*this.#cols+this.#col(x))?.has(index)}
}
export function* indexedSnapSteps(frame:SnapFrame,occlusion:OcclusionIndex,faceIndex:number,x:number,y:number,limit=2048):Generator<void,Point|undefined>{
 if(!occlusion.matches(frame)||frame.wireframe||frame.surfaceEdges||!Number.isFinite(x)||!Number.isFinite(y)||!Number.isFinite(frame.pixelRatio)||!(frame.pixelRatio>0)||!Number.isSafeInteger(limit)||limit<1)return;
 const face=frame.faces[faceIndex];if(!face||face.texture||face.paint.opacity!==1)return;
 const radius=10*frame.pixelRatio,near:{point:Readonly<Point>;screen:Point;distance:number}[]=[];
 for(let corner=0;corner<3;corner++){const point=previewOriginalVertex(face,corner),screen=face.points[corner]!;if(!point||!point.every(Number.isFinite)||!screen.every(Number.isFinite)||screen[0]<0||screen[0]>=frame.width||screen[1]<0||screen[1]>=frame.height)continue;const distance=Math.hypot(screen[0]-x,screen[1]-y);if(distance<=radius)near.push({point,screen,distance});}
 near.sort((a,b)=>a.distance-b.distance);let visited=0;
 const edge=(a:Point,b:Point,x:number,y:number)=>(b[0]-a[0])*(y-a[1])-(b[1]-a[1])*(x-a[0]);
 const segmentDistance=(a:Point,b:Point,x:number,y:number)=>{const dx=b[0]-a[0],dy=b[1]-a[1],size=dx*dx+dy*dy;if(!Number.isFinite(size))return 0;if(size===0)return Math.hypot(x-a[0],y-a[1]);const along=((x-a[0])*dx+(y-a[1])*dy)/size;if(!Number.isFinite(along))return 0;const t=Math.max(0,Math.min(1,along)),distance=Math.hypot(x-a[0]-t*dx,y-a[1]-t*dy);return Number.isFinite(distance)?distance:0;};
 for(const candidate of near){const [sx,sy]=candidate.screen;
  for(let index=frame.faces.length-1;index>=0;index--){if(++visited>Math.min(limit,2048))return;yield;if(!occlusion.mayContain(index,sx,sy))continue;const other=frame.faces[index];if(!other||other.paint.opacity===0)continue;const [a,b,c]=other.points;if(!a.every(Number.isFinite)||!b.every(Number.isFinite)||!c.every(Number.isFinite))return;
   if(sx<Math.min(a[0],b[0],c[0])-1||sx>Math.max(a[0],b[0],c[0])+1||sy<Math.min(a[1],b[1],c[1])-1||sy>Math.max(a[1],b[1],c[1])+1)continue;
   const area=edge(a,b,c[0],c[1]);if(!Number.isFinite(area)||Math.abs(area)<1e-6)break;const ab=edge(a,b,sx,sy),bc=edge(b,c,sx,sy),ca=edge(c,a,sx,sy);if(!Number.isFinite(ab)||!Number.isFinite(bc)||!Number.isFinite(ca))break;const sign=Math.sign(area),inside=sign*ab>=0&&sign*bc>=0&&sign*ca>=0;if(!inside){if(Math.min(segmentDistance(a,b,sx,sy),segmentDistance(b,c,sx,sy),segmentDistance(c,a,sx,sy))<=1)break;continue;}if(other.texture||other.paint.opacity!==1)break;for(let i=0;i<3;i++){const point=previewOriginalVertex(other,i);if(point&&point.every((v,k)=>v===candidate.point[k]))return [...candidate.point] as Point;}break;
  }
 }
}
