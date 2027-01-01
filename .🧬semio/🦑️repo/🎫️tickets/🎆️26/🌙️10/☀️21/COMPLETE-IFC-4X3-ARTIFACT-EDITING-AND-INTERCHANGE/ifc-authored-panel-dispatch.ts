/** 🖼️ Ticket-only unique authored-face panel dispatcher. */
import {inspectCapPanel} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/ifc-cap-panel-source.ts";
import {parseIfc4x3Step,ifcNumber,type IfcIoControl} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import type {IfcSnapshot} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts";
import {snapshotSourceFence} from "./ifc-type-owned-fence.ts";
type Point=readonly [number,number,number];
type OwnerResult={positions:readonly Point[];triangles:readonly (readonly number[])[]};
type Options={signal:AbortSignal;current:()=>void;progress?:IfcIoControl["progress"];planar:(source:string,product:bigint,face:bigint,options:{signal:AbortSignal;current:()=>void;progress?:IfcIoControl["progress"];axes:{axis:number;transverse:number;plane:number}})=>Promise<OwnerResult>};
const refs=(v:any):bigint[]=>{if(v?.kind!=="aggregate"||!Array.isArray(v.value)||v.value.length<1||v.value.length>64)throw Error("panel.refs");return v.value.map((x:any)=>{if(x?.kind!=="reference")throw Error("panel.ref");return x.value})};
const ref=(v:any):bigint=>{if(v?.kind!=="reference")throw Error("panel.ref");return v.value};
/** 🧭 Retains the old panel path and admits one bounded source-owned spline face only. */
export async function resolveAuthoredPanel(snapshot:IfcSnapshot,original:Blob,productId:bigint,options:Options){
 const {signal,current,planar}=options,guard=()=>{signal.throwIfAborted();current()},progress:IfcIoControl["progress"]=value=>{guard();options.progress?.(value);guard()};guard();
 try{const local=await inspectCapPanel(snapshot,original,productId,signal);guard();return{kind:"existing" as const,...local}}catch{guard()}
 if(original.size>65536)throw Error("panel.limit");const source=await original.text();guard();
 const parsed=await parseIfc4x3Step(source,{signal,progress,batchSize:128,maxEntities:4096});guard();const fence=snapshotSourceFence(snapshot,parsed),check=()=>{guard();if(!fence())throw Error("panel.stale")};check();
 const map=new Map(parsed.entities.map(e=>[e.id,e])),get=(id:bigint,name:string)=>{const e=map.get(id);if(!e||e.name!==name||e.complex?.length)throw Error("panel.source");return e};
 const product=map.get(productId);if(!product||product.args.length<7)throw Error("panel.product");const shape=get(ref(product.args[6]),"IFCPRODUCTDEFINITIONSHAPE"),representations=refs(shape.args[2]);if(representations.length!==1)throw Error("panel.owner");const rep=get(representations[0]!,"IFCSHAPEREPRESENTATION"),items=refs(rep.args[3]);if(rep.args[1]?.kind!=="string"||rep.args[1].value!=="Body"||rep.args[2]?.kind!=="string"||items.length!==1)throw Error("panel.owner");let leaf=items[0]!;if(rep.args[2].value==="MappedRepresentation"){const mapped=get(leaf,"IFCMAPPEDITEM"),mapOwner=get(ref(mapped.args[0]),"IFCREPRESENTATIONMAP"),sourceRep=get(ref(mapOwner.args[1]),"IFCSHAPEREPRESENTATION"),sourceItems=refs(sourceRep.args[3]);if(sourceRep.args[2]?.kind!=="string"||sourceRep.args[2].value!=="AdvancedBrep"||sourceItems.length!==1)throw Error("panel.owner");leaf=sourceItems[0]!}else if(rep.args[2].value!=="AdvancedBrep")throw Error("panel.owner");
 const solid=get(leaf,"IFCADVANCEDBREP"),shell=get(ref(solid.args[0]),"IFCCLOSEDSHELL"),faces=refs(shell.args[0]),candidates=faces.filter(id=>{const face=get(id,"IFCADVANCEDFACE");return map.get(ref(face.args[1]))?.name==="IFCBSPLINESURFACEWITHKNOTS"});if(!candidates.length||candidates.length>2||new Set(faces).size!==faces.length)throw Error("panel.candidates");
 const found:{faceId:bigint;result:OwnerResult}[]=[];
 for(const faceId of candidates){
  const face=get(faceId,"IFCADVANCEDFACE"),surface=get(ref(face.args[1]),"IFCBSPLINESURFACEWITHKNOTS"),rows=surface.args[2];if(rows?.kind!=="aggregate"||rows.value.length!==4)continue;
  const points=rows.value.map(row=>{if(row.kind!=="aggregate"||row.value.length!==2)throw Error("panel.net");return row.value.map(value=>{const p=get(ref(value),"IFCCARTESIANPOINT"),v=p.args[0];if(v?.kind!=="aggregate"||v.value.length!==3)throw Error("panel.point");return v.value.map(ifcNumber)})});
  const axes:{axis:number;transverse:number;plane:number}[]=[];
  for(let axis=0;axis<3;axis++)for(let transverse=0;transverse<3;transverse++){if(axis===transverse)continue;const plane=3-axis-transverse,sign=Math.sign(points[1]![0]![axis]!-points[0]![0]![axis]!),separation=points[0]![1]![transverse]!-points[0]![0]![transverse]!;if(!sign||!separation)continue;if(points.some((row,i)=>row[0]![axis]!==row[1]![axis]||row[0]![plane]!==points[0]![0]![plane]||row[1]![plane]!==points[0]![0]![plane]||row[0]![transverse]!==points[0]![0]![transverse]||row[1]![transverse]!==points[0]![1]![transverse]||i<3&&Math.sign(points[i+1]![0]![axis]!-row[0]![axis]!)!==sign))continue;axes.push({axis,transverse,plane})}
  if(axes.length!==1)continue;check();try{const result=await planar(source,productId,faceId,{signal,current:guard,progress,axes:axes[0]!});check();found.push({faceId,result})}catch{check()}
 }
 if(found.length!==1)throw Error("panel.ambiguous");const {faceId,result}=found[0]!,tri=result.triangles[0];if(!tri||tri.length!==3||result.positions.length!==4)throw Error("panel.mesh");const [a,b,c]=tri.map(i=>result.positions[i]!),u=b!.map((n,i)=>n-a![i]!),v=c!.map((n,i)=>n-a![i]!),normal=[u[1]!*v[2]!-u[2]!*v[1]!,u[2]!*v[0]!-u[0]!*v[2]!,u[0]!*v[1]!-u[1]!*v[0]!];if(!normal.every(Number.isFinite)||!(Math.max(...normal.map(Math.abs))>0))throw Error("panel.normal");
 const axis=normal.map(Math.abs).indexOf(Math.max(...normal.map(Math.abs)));check();return{kind:"planar-world" as const,faceId,positions:result.positions,axis,current:check};
}
/** 📺 Mirrors the existing 240-pixel diagnostic panel framing. */
export function projectAuthoredPanel(value:{axis:number;positions:readonly (readonly number[])[];current?:()=>void}){
 value.current?.();
 const x=(value.axis+1)%3,y=(value.axis+2)%3,xs=value.positions.map(p=>p[x]!),ys=value.positions.map(p=>p[y]!),minX=Math.min(...xs),maxX=Math.max(...xs),minY=Math.min(...ys),maxY=Math.max(...ys),span=Math.max(maxX-minX,maxY-minY),scale=200/span,cx=minX/2+maxX/2,cy=minY/2+maxY/2;if(!(span>0)||![span,scale,cx,cy].every(Number.isFinite))throw Error("panel.projection");const projected=value.positions.map(p=>[120+(p[x]!-cx)*scale,120-(p[y]!-cy)*scale] as const);value.current?.();return projected;
}
