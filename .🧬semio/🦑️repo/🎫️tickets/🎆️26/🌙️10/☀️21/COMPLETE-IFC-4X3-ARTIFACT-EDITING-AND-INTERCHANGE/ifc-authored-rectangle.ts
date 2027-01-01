/** 📐 Certifies one bounded monotone, separated authored rectangle. */
import {parseIfc4x3Step,ifcNumber} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import type {IfcEntity,IfcValue} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts";
import {admitIfcCubicLinearSurface} from "./ifc-cubic-linear-surface.ts";
import {verifyAuthoredCubicEdge} from "./ifc-authored-cubic-edge.ts";
type Lookup=(id:bigint)=>IfcEntity|undefined;
type Exact=readonly [bigint,bigint,bigint];
const unit=10n**16n;
const id=(v:IfcValue|undefined)=>{if(v?.kind!=="reference"||v.value<=0n)throw Error("rectangle.reference");return v.value};
const list=(v:IfcValue|undefined,n:number)=>{if(v?.kind!=="aggregate"||v.value.length!==n)throw Error("rectangle.list");return v.value};
const flag=(v:IfcValue|undefined)=>{if(v?.kind!=="enum"||(v.value!=="T"&&v.value!=="F"))throw Error("rectangle.flag");return v.value==="T"};
const get=(lookup:Lookup,key:bigint,name:string,n:number)=>{const e=lookup(key);if(e?.id!==key||e.name!==name||e.args.length!==n||e.complex?.length)throw Error("rectangle.entity");return e};
function decimal(value:string):bigint{const m=/^([+-]?)([0-9]{1,32})(?:\.([0-9]{0,16}))?$/.exec(value.trim());if(!m)throw Error("rectangle.decimal");const n=BigInt(m[2]!)*unit+BigInt((m[3]??"").padEnd(16,"0"));return m[1]==="-"?-n:n}
function sourcePoints(source:string){
 if(source.includes("/*")||source.includes("*/"))throw Error("rectangle.lexical");
 const lines=source.split(/\r?\n/);for(const line of lines)if([...line].filter(c=>c==="'").length%2!==0||[...line].filter(c=>c==='"').length%2!==0)throw Error("rectangle.lexical");
 const data=lines.map((line,index)=>line.trim().toUpperCase()==="DATA;"?index:-1).filter(index=>index>=0);if(data.length!==1)throw Error("rectangle.lexical");
 const end=lines.findIndex((line,index)=>index>data[0]!&&line.trim().toUpperCase()==="ENDSEC;");if(end<0)throw Error("rectangle.lexical");
 const points=new Map<bigint,Exact>();
 for(const line of lines.slice(data[0]!+1,end)){const m=/^\s*#([0-9]+)\s*=\s*IFCCARTESIANPOINT\s*\(\s*\(([^()]*)\)\s*\)\s*;\s*$/i.exec(line);if(!m)continue;const key=BigInt(m[1]!);if(points.has(key))throw Error("rectangle.identity");const v=m[2]!.split(",");if(v.length!==3)continue;points.set(key,[decimal(v[0]!),decimal(v[1]!),decimal(v[2]!)]);}
 return points;
}
/** 🔒 Proves one real-valued rectangle; source lookup and work are bounded and fail closed. */
export async function certifyAuthoredRectangle(source:string,options:{face:bigint;axis:number;transverse:number;signal?:AbortSignal;progress?:(done:number,total:number)=>void}){
 const {face:faceId,axis,transverse,signal,progress}=options;signal?.throwIfAborted();
 if(typeof source!=="string"||source.length>65536||!Number.isInteger(axis)||!Number.isInteger(transverse)||axis<0||axis>2||transverse<0||transverse>2||axis===transverse||faceId<=0n)throw RangeError("rectangle.limit");
 const bytes=new TextEncoder().encode(source);if(bytes.length>65536)throw RangeError("rectangle.limit");const digest=Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",bytes)),v=>v.toString(16).padStart(2,"0")).join("");signal?.throwIfAborted();
 const snapshot=await parseIfc4x3Step(source,{signal,batchSize:128,maxEntities:4096});signal?.throwIfAborted();if(snapshot.entities.length>4096)throw RangeError("rectangle.limit");
 const graph=new Map<bigint,IfcEntity>();for(const entity of snapshot.entities){if(graph.has(entity.id))throw Error("rectangle.identity");graph.set(entity.id,entity)}const lookup:Lookup=key=>graph.get(key),points=sourcePoints(source);
 progress?.(1,2);signal?.throwIfAborted();await new Promise<void>(resolve=>setTimeout(resolve,0));signal?.throwIfAborted();
 const face=get(lookup,faceId,"IFCADVANCEDFACE",3),faceForward=flag(face.args[2]),bound=get(lookup,id(list(face.args[0],1)[0]),"IFCFACEOUTERBOUND",2),boundForward=flag(bound.args[1]),loop=get(lookup,id(bound.args[0]),"IFCEDGELOOP",1),members=list(loop.args[0],4).map(id);
 if(new Set(members).size!==4)throw Error("rectangle.loop");
 const surface=get(lookup,id(face.args[1]),"IFCBSPLINESURFACEWITHKNOTS",12);if(flag(surface.args[6]))throw Error("rectangle.surface");
 const patch=admitIfcCubicLinearSurface(lookup,surface.id),net=list(surface.args[2],4).map(row=>list(row,2).map(id)),values=net.map(row=>row.map(key=>{const e=get(lookup,key,"IFCCARTESIANPOINT",1),coords=list(e.args[0],3).map(ifcNumber),exact=points.get(key);if(!coords.every(Number.isFinite)||!exact)throw Error("rectangle.point");return exact}));
 const corners=[net[0]![0]!,net[0]![1]!,net[3]![1]!,net[3]![0]!];if(new Set(corners).size!==4)throw Error("rectangle.corners");
 const starts:bigint[]=[],ends:bigint[]=[],vertexIds:bigint[]=[],vertexEnds:bigint[]=[],edgeIds:bigint[]=[],cubicColumns:number[]=[],linearRows:number[]=[];
 for(const member of members){
  const oriented=get(lookup,member,"IFCORIENTEDEDGE",4);if(oriented.args[0]?.kind!=="derived"||oriented.args[1]?.kind!=="derived")throw Error("rectangle.oriented");
  const direction=flag(oriented.args[3]),edge=get(lookup,id(oriented.args[2]),"IFCEDGECURVE",4);if(!flag(edge.args[3]))throw Error("rectangle.sense");
  const first=id(edge.args[0]),last=id(edge.args[1]),firstPoint=id(get(lookup,first,"IFCVERTEXPOINT",1).args[0]),lastPoint=id(get(lookup,last,"IFCVERTEXPOINT",1).args[0]);starts.push(direction?firstPoint:lastPoint);ends.push(direction?lastPoint:firstPoint);vertexIds.push(direction?first:last);vertexEnds.push(direction?last:first);edgeIds.push(edge.id);
  const curve=lookup(id(edge.args[2]));
  if(curve?.name==="IFCBSPLINECURVEWITHKNOTS"){const proof=verifyAuthoredCubicEdge(lookup,faceId,member);cubicColumns.push(proof.column)}
  else if(curve?.name==="IFCPOLYLINE"&&curve.args.length===1&&!curve.complex?.length){
   const endpoints=list(curve.args[0],2).map(id);if(endpoints[0]!==firstPoint||endpoints[1]!==lastPoint)throw Error("rectangle.line");
   const row=[0,3].filter(i=>(endpoints[0]===net[i]![0]&&endpoints[1]===net[i]![1])||(endpoints[1]===net[i]![0]&&endpoints[0]===net[i]![1]));if(row.length!==1)throw Error("rectangle.line");linearRows.push(row[0]!);
  }else throw Error("rectangle.curve");
 }
 if(new Set(edgeIds).size!==4||new Set(vertexIds).size!==4||new Set(starts).size!==4||starts.some((x,i)=>ends[i]!==starts[(i+1)%4]||vertexEnds[i]!==vertexIds[(i+1)%4])||cubicColumns.length!==2||new Set(cubicColumns).size!==2||linearRows.length!==2||new Set(linearRows).size!==2)throw Error("rectangle.connectivity");
 const order=starts.map(p=>corners.indexOf(p));if(order.some(i=>i<0)||new Set(order).size!==4)throw Error("rectangle.corners");
 const step=(order[1]!-order[0]!+4)%4;if((step!==1&&step!==3)||order.some((x,i)=>(order[(i+1)%4]!-x+4)%4!==step))throw Error("rectangle.orientation");
 const sign=(step===1?-1:1)*(boundForward?1:-1);if(sign!==(faceForward?1:-1))throw Error("rectangle.orientation");
 const separations:bigint[]=[],derivatives:bigint[]=[];
 for(let i=0;i<4;i++){const a=values[i]![0]!,b=values[i]![1]!;if(a[axis]!==b[axis])throw Error("rectangle.axis-separation");const separation=b[transverse]!-a[transverse]!;if(separation<=0n)throw Error("rectangle.transverse");separations.push(separation);if(i<3)for(let j=0;j<2;j++){const d=3n*(values[i+1]![j]![axis]!-values[i]![j]![axis]!);if(d<=0n)throw Error("rectangle.monotonicity");derivatives.push(d)}}
 const minimum=(values:bigint[])=>values.reduce((a,b)=>a<b?a:b);
 signal?.throwIfAborted();progress?.(2,2);signal?.throwIfAborted();
 return Object.freeze({status:"diagnostic-regular-rectangle" as const,sourceSha256:digest,face:faceId,surface:surface.id,axis,transverse,derivativeMin:String(minimum(derivatives)),separationMin:String(minimum(separations)),denominator:String(unit),uDomain:patch.domain.u,vDomain:patch.domain.v,vertices:Object.freeze([...vertexIds]),edges:Object.freeze([...edgeIds])});
}
