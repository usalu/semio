/** 🌐 Runs the source-bound painter against an actual browser Canvas. */
import {Triangle,Vector3} from "three";
import fixture from "./ifc-positive-solid-fixture.json";
import {provePositiveTypeTexture} from "./ifc-positive-preview-proof.ts";
import {positivePainterExperiment} from "./ifc-positive-painter-experiment.ts";
import {parseIfc4x3Step} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import {previewIfc4x3Type} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/type-preview.ts";
import {previewProjection,type Point} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/render.ts";
import {clipSectionTriangle} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/section.ts";

/** 🧪 Returns per-face geometric and pixel observations for an exact authored IFC source. */
export async function runPositiveCanvas(source:string,clipped:boolean){
 const mesh=(await previewIfc4x3Type(await parseIfc4x3Step(source),43n)).artifact![0]!;let live=true;
 const owner=await provePositiveTypeTexture(source,mesh,{signal:new AbortController().signal,isCurrent:()=>live});if(!owner)throw Error("owner refused");
 const canvas=document.createElement("canvas");canvas.width=640;canvas.height=480;const ctx=canvas.getContext("2d",{willReadFrequently:true})!;
 const camera={yaw:.25,pitch:.6,zoom:1,panX:0,panY:0},section=clipped?{axis:"x",side:"positive",offset:0} as const:undefined;
 const frame={view:{meshes:[mesh],center:[0,0,0] as Point,radius:4},camera,width:640,height:480,pixelRatio:1,selected:"",surfaceEdges:false,identify:()=>undefined,section};
 const project=previewProjection(frame).project,eye=new Vector3(Math.sin(camera.yaw)*Math.cos(camera.pitch),Math.cos(camera.yaw)*Math.cos(camera.pitch),Math.sin(camera.pitch));
 const expected:{points:Point[];uv:number[][];positive:boolean;depth:number}[]=[];
 for(let offset=0;offset<mesh.indices.length;offset+=3){const p=mesh.indices.slice(offset,offset+3).map(i=>mesh.positions[i]!) as [Point,Point,Point],normal=new Triangle(...p.map(v=>new Vector3(...v)) as [Vector3,Vector3,Vector3]).getNormal(new Vector3()),positive=normal.dot(eye)>0;
  const fragments=section?clipSectionTriangle(p,section).map(row=>row.map(v=>v.position)): [p];for(const row of fragments){const points=row.map(project),triangle=new Triangle(...p.map(v=>new Vector3(...v)) as [Vector3,Vector3,Vector3]);const uv=row.map(point=>{const weights=triangle.getBarycoord(new Vector3(...point),new Vector3())!;return [0,1].map(axis=>[0,1,2].reduce((sum,i)=>sum+weights.getComponent(i)*fixture.uv[fixture.uvIndices[offset/3]![i]!-1]![axis]!*2,0));});expected.push({points,uv,positive,depth:points.reduce((s,v)=>s+v[2],0)});}}
 expected.sort((a,b)=>a.depth-b.depth);
 let path:number[][]=[],events:{kind:string;points:number[][];pixel:number[];sample:number[];expected:number[]}[]=[];
 const move=ctx.moveTo.bind(ctx),line=ctx.lineTo.bind(ctx),begin=ctx.beginPath.bind(ctx),fill=ctx.fill.bind(ctx),draw=ctx.drawImage.bind(ctx);
 ctx.beginPath=()=>{path=[];begin()};ctx.moveTo=(x,y)=>{path.push([x,y]);move(x,y)};ctx.lineTo=(x,y)=>{path.push([x,y]);line(x,y)};
 const sample=(textured=false)=>{const [a,b,c]=path,det=(b![1]!-c![1]!)*(a![0]!-c![0]!)+(c![0]!-b![0]!)*(a![1]!-c![1]!);if(!Number.isFinite(det)||Math.abs(det)<1)throw Error("small face");const inverse=textured?ctx.getTransform().inverse():undefined;
  for(let i=2;i<=6;i++)for(let j=2;j<=8-i;j++){const k=10-i-j;if(k<2)continue;const x=Math.floor((i*a![0]!+j*b![0]!+k*c![0]!)/10),y=Math.floor((i*a![1]!+j*b![1]!+k*c![1]!)/10);if(x<0||y<0||x>=canvas.width||y>=canvas.height)continue;const sx=x+.5,sy=y+.5,wa=((b![1]!-c![1]!)*(sx-c![0]!)+(c![0]!-b![0]!)*(sy-c![1]!))/det,wb=((c![1]!-a![1]!)*(sx-c![0]!)+(a![0]!-c![0]!)*(sy-c![1]!))/det;if(Math.min(wa,wb,1-wa-wb)<.12)continue;
   const q=inverse?new DOMPoint(sx,sy).matrixTransform(inverse):undefined;if(q&&([q.x,q.y].some(v=>v<.08||v>1.92||Math.abs(v-1)<.08)))continue;return {x,y,pixel:Array.from(ctx.getImageData(x,y,1,1).data),q};
  }throw Error("no interior sample away from texture boundaries");};
 ctx.fill=(()=>{fill();const {x,y,pixel}=sample(),swatch=document.createElement("canvas");swatch.width=swatch.height=1;const c=swatch.getContext("2d")!;c.fillStyle=ctx.fillStyle;c.globalAlpha=ctx.globalAlpha;c.fillRect(0,0,1,1);events.push({kind:"fill",points:path.map(p=>[...p]),pixel,sample:[x,y],expected:Array.from(c.getImageData(0,0,1,1).data)});}) as typeof ctx.fill;
 ctx.drawImage=((image:CanvasImageSource,dx:number,dy:number)=>{draw(image,dx,dy);const {x,y,pixel,q:position}=sample(true),q=position!;const rgba=[[255,0,0,255],[0,255,0,255],[0,0,255,255],[255,255,0,255]],u=Math.floor(q.x),v=Math.floor(q.y);if(u<0||u>1||v<0||v>1||Math.abs(q.x-1)<.01||Math.abs(q.y-1)<.01)throw Error("sample on texel boundary");events.push({kind:"texture",points:path.map(p=>[...p]),pixel,sample:[x,y],expected:rgba[u+2*v]!});}) as typeof ctx.drawImage;
 const painter=positivePainterExperiment(ctx,frame,mesh,owner,()=>live);if(!painter)throw Error("painter refused");painter.paint();const current=events;events=[];live=false;ctx.clearRect(0,0,640,480);painter.paint();return {current,stale:events,expected,count:painter.count};
}
