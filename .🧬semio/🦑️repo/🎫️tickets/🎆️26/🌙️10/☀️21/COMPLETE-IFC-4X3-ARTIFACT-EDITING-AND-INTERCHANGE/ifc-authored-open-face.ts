/** 🖼️ Certifies and samples one pinned neutral open face as a diagnostic only. */
import {parseIfc4x3Step,ifcNumber} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import type {IfcEntity,IfcValue} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts";
import {admitIfcCubicLinearSurface} from "./ifc-cubic-linear-surface.ts";
import {verifyAuthoredCubicEdge} from "./ifc-authored-cubic-edge.ts";
import cases from "./ifc-authored-open-face-case.json";
type Lookup=(id:bigint)=>IfcEntity|undefined;
type Point=readonly [number,number,number];
const id=(value:IfcValue|undefined)=>{if(value?.kind!=="reference")throw Error("face.reference");return value.value};
const list=(value:IfcValue|undefined,n:number)=>{if(value?.kind!=="aggregate"||value.value.length!==n)throw Error("face.list");return value.value};
const get=(lookup:Lookup,key:bigint,name:string,n:number)=>{const entity=lookup(key);if(entity?.id!==key||entity.name!==name||entity.args.length!==n||entity.complex?.length)throw Error("face.entity");return entity};
const sense=(v:IfcValue|undefined)=>{if(v?.kind!=="enum"||!["T","F"].includes(v.value))throw Error("face.sense");return v.value==="T"};
/** 🔗 Checks the neutral face boundary; this function alone does not establish surface regularity. */
export function verifyDiagnosticFaceBoundary(lookup:Lookup){
 const face=get(lookup,BigInt(cases.face),"IFCADVANCEDFACE",3);if(id(face.args[1])!==BigInt(cases.surface)||sense(face.args[2]))throw Error("face.surface");
 const bound=get(lookup,id(list(face.args[0],1)[0]),"IFCFACEOUTERBOUND",2);if(bound.id!==BigInt(cases.bound)||!sense(bound.args[1]))throw Error("face.bound");
 const loop=get(lookup,id(bound.args[0]),"IFCEDGELOOP",1);if(loop.id!==BigInt(cases.loop))throw Error("face.loop");
 const members=list(loop.args[0],4).map(id);if(members.some((v,i)=>v!==BigInt(cases.oriented[i]!))||new Set(members).size!==4)throw Error("face.loop");
 const surface=get(lookup,BigInt(cases.surface),"IFCBSPLINESURFACEWITHKNOTS",12),rows=list(surface.args[2],4).map(row=>list(row,2).map(id)),starts:bigint[]=[],ends:bigint[]=[],edgeIds:bigint[]=[];
 for(let i=0;i<4;i++){
  const oriented=get(lookup,members[i]!,"IFCORIENTEDEDGE",4),forward=sense(oriented.args[3]),edge=get(lookup,id(oriented.args[2]),"IFCEDGECURVE",4);
  if(edge.id!==BigInt(cases.edges[i]!))throw Error("face.edge");
  const a=id(edge.args[0]),b=id(edge.args[1]);starts.push(forward?a:b);ends.push(forward?b:a);edgeIds.push(edge.id);
  if(i===1||i===3){const proof=verifyAuthoredCubicEdge(lookup,face.id,oriented.id);if(proof.column!==(i===1?1:0))throw Error("face.curve")}
  else{
   if(!sense(edge.args[3]))throw Error("face.sense");
   const poly=get(lookup,id(edge.args[2]),"IFCPOLYLINE",1),points=list(poly.args[0],2).map(id),vertices=[get(lookup,a,"IFCVERTEXPOINT",1),get(lookup,b,"IFCVERTEXPOINT",1)];
   if(points.some((v,j)=>v!==id(vertices[j]!.args[0])))throw Error("face.line");
   const expected=i===0?[rows[0]![0]!,rows[0]![1]!]:[rows[3]![1]!,rows[3]![0]!];
   if(points.some((v,j)=>v!==expected[j]))throw Error("face.line");
  }
 }
 if(new Set(edgeIds).size!==4||new Set(starts).size!==4||starts.some((v,i)=>v!==BigInt(cases.vertices[i]!)||ends[i]!==starts[(i+1)%4]))throw Error("face.connectivity");
 const points=starts.map(v=>{const vertex=get(lookup,v,"IFCVERTEXPOINT",1),point=get(lookup,id(vertex.args[0]),"IFCCARTESIANPOINT",1);return list(point.args[0],3).map(ifcNumber)});
 if(new Set(points.map(p=>JSON.stringify(p))).size!==4||points.some(p=>!p.every(Number.isFinite)))throw Error("face.vertices");
 return Object.freeze({face:face.id,surface:surface.id,vertices:Object.freeze(starts),edges:Object.freeze(edgeIds)});
}
const mix=(a:Point,b:Point,t:number):Point=>[(1-t)*a[0]+t*b[0],(1-t)*a[1]+t*b[1],(1-t)*a[2]+t*b[2]];
const minus=(a:Point,b:Point):Point=>[a[0]-b[0],a[1]-b[1],a[2]-b[2]];
const cubic=(p:readonly Point[],t:number):Point=>mix(mix(mix(p[0]!,p[1]!,t),mix(p[1]!,p[2]!,t),t),mix(mix(p[1]!,p[2]!,t),mix(p[2]!,p[3]!,t),t),t);
function normal(net:readonly (readonly Point[])[],u:number,v:number):Point{
 const along=net.map(row=>minus(row[1]!,row[0]!)),du=net.slice(0,3).map((row,i)=>{const a=mix(row[0]!,row[1]!,v),b=mix(net[i+1]![0]!,net[i+1]![1]!,v),d=minus(b,a);return [3*d[0],3*d[1],3*d[2]] as Point}),a=mix(mix(du[0]!,du[1]!,u),mix(du[1]!,du[2]!,u),u),b=cubic(along,u),n:Point=[b[1]*a[2]-b[2]*a[1],b[2]*a[0]-b[0]*a[2],b[0]*a[1]-b[1]*a[0]],length=Math.hypot(...n);
 if(!(length>0)||!Number.isFinite(length))throw Error("face.normal");return [n[0]/length,n[1]/length,n[2]/length];
}
/** 🧭 Returns only a bounded diagnostic for the exact neutral source, never a solid. */
export async function readDiagnosticAuthoredFace(source:string,options:{segments:number;signal?:AbortSignal;progress?:(completed:number,total:number)=>void}){
 const {segments,signal,progress}=options;signal?.throwIfAborted();if(typeof source!=="string"||source.length>250000||!Number.isInteger(segments)||segments<1||segments>32)throw RangeError("face.limit");
 const bytes=new TextEncoder().encode(source);if(bytes.length>250000)throw RangeError("face.limit");const digest=Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",bytes)),v=>v.toString(16).padStart(2,"0")).join("");signal?.throwIfAborted();if(digest!==cases.source)throw Error("face.source-digest");
 const snapshot=await parseIfc4x3Step(source,{signal,batchSize:128}),graph=new Map<bigint,IfcEntity>();for(const entity of snapshot.entities){if(graph.has(entity.id))throw Error("face.identity");graph.set(entity.id,entity)}const lookup:Lookup=id=>graph.get(id);verifyDiagnosticFaceBoundary(lookup);
 const surface=get(lookup,BigInt(cases.surface),"IFCBSPLINESURFACEWITHKNOTS",12),patch=admitIfcCubicLinearSurface(lookup,surface.id),net=list(surface.args[2],4).map(row=>list(row,2).map(value=>{const point=get(lookup,id(value),"IFCCARTESIANPOINT",1),v=list(point.args[0],3).map(ifcNumber);if(!v.every(Number.isFinite))throw Error("face.point");return v as unknown as Point}));
 const vertices:Point[]=[],normals:Point[]=[],triangles:(readonly [number,number,number])[]=[],total=(segments+1)**2+segments**2;let work=0;
 const checkpoint=async()=>{if(++work%128===0){signal?.throwIfAborted();progress?.(work,total);signal?.throwIfAborted();await new Promise<void>(resolve=>setTimeout(resolve,0));signal?.throwIfAborted()}};
 for(let i=0;i<=segments;i++)for(let j=0;j<=segments;j++){const u=i/segments,v=j/segments,up=patch.domain.u[0]+u*(patch.domain.u[1]-patch.domain.u[0]),vp=patch.domain.v[0]+v*(patch.domain.v[1]-patch.domain.v[0]);vertices.push(Object.freeze([...patch.sample(up,vp)]) as Point);normals.push(Object.freeze(normal(net,u,v)));await checkpoint()}
 for(let i=0;i<segments;i++)for(let j=0;j<segments;j++){const a=i*(segments+1)+j,b=a+1,d=(i+1)*(segments+1)+j,c=d+1;triangles.push(Object.freeze([a,b,c]),Object.freeze([a,c,d]));await checkpoint()}
 signal?.throwIfAborted();progress?.(total,total);signal?.throwIfAborted();return Object.freeze({status:"diagnostic-open-face" as const,face:surface.id===BigInt(cases.surface)?BigInt(cases.face):undefined,vertices:Object.freeze(vertices),normals:Object.freeze(normals),triangles:Object.freeze(triangles)});
}
