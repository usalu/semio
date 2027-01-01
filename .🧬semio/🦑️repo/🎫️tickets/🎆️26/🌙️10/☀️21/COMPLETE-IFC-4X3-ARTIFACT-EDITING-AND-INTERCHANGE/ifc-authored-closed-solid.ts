/** 🧱 Certifies a complete rectangular AdvancedBrep from its authored faces and edge curves. */
import type {IfcEntity,IfcValue} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts";
import {IfcStepReader} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step-reader.ts";
import {prepareIfcStepSource} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step-source.ts";
import {ifcNumber,parseIfc4x3Step,type IfcIoControl} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";

type Exact=readonly [bigint,bigint,bigint];
type Point=[number,number,number];
type Direction={axis:number;sign:1|-1};
type Edge={id:bigint;start:bigint;end:bigint};
type Ring=[bigint,bigint,bigint,bigint];
const unit=10n**16n;
const axes=[0,1,2] as const;
const refuse=(reason:string):never=>{throw Error("ifc.brep.closed-solid."+reason);};
const same=(a:Exact,b:Exact)=>axes.every(i=>a[i]===b[i]);
const vector=(a:Exact,b:Exact):Exact=>[b[0]-a[0],b[1]-a[1],b[2]-a[2]];
const cross=(a:Exact,b:Exact):Exact=>[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]];
function direction(p:Exact):Direction{
 const active=axes.filter(axis=>p[axis]!==0n);
 if(active.length!==1)return refuse("axis");
 const axis=active[0]!;return {axis,sign:p[axis]!>0n?1:-1};
}
function decimal(token:string):bigint|undefined{
 const match=/^([+-]?)([0-9]{1,32})\.([0-9]{0,64})(?:[Ee]([+-]?[0-9]{1,3}))?$/u.exec(token);
 if(!match)return;
 const power=16+Number(match[4]??0)-match[3]!.length;
 if(Math.abs(power)>64)return;
 const n=BigInt(match[2]!+match[3]!)*(match[1]==="-"?-1n:1n),factor=10n**BigInt(Math.abs(power));
 if(power>=0)return n*factor;
 if(n%factor===0n)return n/factor;
}

async function exactVectors(source:string,control:IfcIoControl){
 const reader=new IfcStepReader(await prepareIfcStepSource(source,control),control),result=new Map<bigint,Exact>();
 await reader.take("ISO-10303-21");await reader.take(";");await reader.take("HEADER");await reader.take(";");
 for(const label of ["FILE_DESCRIPTION","FILE_NAME","FILE_SCHEMA"]){
  if(await reader.word()!==label)return refuse("header");
  await reader.args();await reader.take(";");
 }
 await reader.take("ENDSEC");await reader.take(";");await reader.take("DATA");await reader.take(";");
 while(!await reader.is("ENDSEC")){
  const id=await reader.id();await reader.take("=");
  if(await reader.is("(")){await reader.skipStatementTail("closed-solid-vectors");continue;}
  const name=await reader.word();
  if(name!=="IFCCARTESIANPOINT"&&name!=="IFCDIRECTION"){await reader.skipStatementTail("closed-solid-vectors");continue;}
  await reader.take("(");await reader.take("(");
  const values:(bigint|undefined)[]=[];
  for(;;){
   if(values.length===3)return refuse("vector");
   await reader.skip();const from=reader.at;
   await reader.value(2);
   values.push(decimal(reader.text.slice(from,reader.at)));
   if(!await reader.is(","))break;
   await reader.take(",");
  }
  await reader.take(")");await reader.take(")");await reader.take(";");
  if(values.length===3&&values.every(x=>x!==undefined))result.set(id,values as [bigint,bigint,bigint]);
 }
 return result;
}

function reference(value:IfcValue|undefined){
 if(value?.kind!=="reference")return refuse("reference");
 return value.value;
}
function list(value:IfcValue|undefined,min:number,max=min){
 if(value?.kind!=="aggregate"||value.value.length<min||value.value.length>max)return refuse("aggregate");
 return value.value;
}
function bool(value:IfcValue|undefined):boolean{
 if(value?.kind!=="enum"||value.value!=="T"&&value.value!=="F")return refuse("boolean");
 return value.value==="T";
}
function integer(value:IfcValue|undefined,expected:bigint){
 if(value?.kind!=="integer"||value.value!==expected)return refuse("degree");
}
function knots(multiplicity:IfcValue|undefined,values:IfcValue|undefined,clamp:bigint){
 for(const x of list(multiplicity,2))integer(x,clamp);
 const [first,last]=list(values,2).map(value=>ifcNumber(value));
 if(!Number.isFinite(first)||!Number.isFinite(last)||!(last!>first!))return refuse("knots");
}
function monotone(points:readonly Exact[]){
 const first=points[0]!,last=points.at(-1)!,flow=direction(vector(first,last));
 let previous=first[flow.axis]!;
 for(const p of points){
  if(axes.some(axis=>axis!==flow.axis&&p[axis]!==first[axis]))return refuse("curved-edge");
  const next=p[flow.axis]!;
  if(flow.sign>0?next<previous:next>previous)return refuse("edge-direction");
  previous=next;
 }
 return flow;
}

/** 🔐 Reads real authored rectangles with straight polyline or clamped cubic edge curves. */
export async function certifyIfcAuthoredClosedSolid(source:string,item:bigint,request:IfcIoControl={}){
 request.signal?.throwIfAborted();
 if(typeof source!=="string"||source.length>1_048_576||new TextEncoder().encode(source).length>1_048_576)return refuse("source-budget");
 const control={...request,maxEntities:Math.min(4096,request.maxEntities??4096),maxValues:Math.min(65536,request.maxValues??65536),batchSize:128};
 const snapshot=await parseIfc4x3Step(source,control),vectors=await exactVectors(source,control);
 const entities=new Map(snapshot.entities.map(row=>[row.id,row]));
 const entity=(id:bigint,name?:string,size?:number):IfcEntity=>{
  const e=entities.get(id);
  if(!e||e.complex?.length||name&&e.name!==name||size!==undefined&&e.args.length!==size)return refuse("entity");
  return e;
 };
 const get=(value:IfcValue|undefined,name?:string,size?:number)=>entity(reference(value),name,size);
 const exact=(value:IfcValue|undefined,name:string)=>{
  const e=get(value,name,1),p=vectors.get(e.id);
  if(!p)return refuse("exact-vector");
  return p;
 };
 const vertices=new Map<bigint,Exact>();
 const vertex=(value:IfcValue|undefined)=>{
  const node=get(value,"IFCVERTEXPOINT",1);
  if(!vertices.has(node.id)){
   if(vertices.size===8)return refuse("vertices");
   vertices.set(node.id,exact(node.args[0],"IFCCARTESIANPOINT"));
  }
  return node.id;
 };
 const edges=new Map<bigint,{edge:Edge;uses:number[]}>();
 function edge(value:IfcValue|undefined){
  const node=get(value,"IFCEDGECURVE",4),old=edges.get(node.id);
  if(old)return old;
  if(edges.size===12)return refuse("edges");
  const start=vertex(node.args[0]),end=vertex(node.args[1]),curve=get(node.args[2]),sense=bool(node.args[3]);
  let controls:IfcValue[];
  if(curve.name==="IFCPOLYLINE"&&curve.args.length===1)controls=list(curve.args[0],2,16);
  else if(curve.name==="IFCBSPLINECURVEWITHKNOTS"&&curve.args.length===8){
   integer(curve.args[0],3n);knots(curve.args[5],curve.args[6],4n);
   if(bool(curve.args[3])||bool(curve.args[4]))return refuse("closed-curve");
   controls=list(curve.args[1],4);
  }else return refuse("curve");
  const points=controls.map(value=>exact(value,"IFCCARTESIANPOINT"));
  if(!same(points[0]!,vertices.get(sense?start:end)!)||!same(points.at(-1)!,vertices.get(sense?end:start)!))return refuse("edge-endpoint");
  monotone(points);
  const result={edge:{id:node.id,start,end},uses:[] as number[]};
  edges.set(node.id,result);return result;
 }

 function surfaceNormal(value:IfcValue|undefined,points:readonly Exact[]):Direction{
  const surface=get(value);
  if(surface.name==="IFCPLANE"&&surface.args.length===1){
   const position=get(surface.args[0],"IFCAXIS2PLACEMENT3D",3),origin=exact(position.args[0],"IFCCARTESIANPOINT");
   const n=direction(exact(position.args[1],"IFCDIRECTION")),x=exact(position.args[2],"IFCDIRECTION");
   if(x[n.axis]!==0n||x.every(coordinate=>coordinate===0n)||points.some(p=>p[n.axis]!==origin[n.axis]))return refuse("plane");
   return n;
  }
  if(surface.name!=="IFCBSPLINESURFACEWITHKNOTS"||surface.args.length!==12)return refuse("surface");
  integer(surface.args[0],3n);integer(surface.args[1],1n);
  knots(surface.args[7],surface.args[9],4n);knots(surface.args[8],surface.args[10],2n);
  if(bool(surface.args[4])||bool(surface.args[5])||bool(surface.args[6]))return refuse("closed-spline");
  const net=list(surface.args[2],4).map(row=>list(row,2).map(point=>exact(point,"IFCCARTESIANPOINT")));
  const first=net.map(row=>row[0]!),second=net.map(row=>row[1]!);
  const left=monotone(first),right=monotone(second);
  const base=first[0]!,gap=vector(base,second[0]!),across=direction(gap);
  if(left.axis!==right.axis||left.sign!==right.sign||left.axis===across.axis||net.some(([a,b])=>{
   const offset=vector(a!,b!);
   return axes.some(axis=>axis!==left.axis&&offset[axis]!==gap[axis]);
  }))return refuse("spline-chart");
  const corners=[first[0]!,first[3]!,second[3]!,second[0]!];
  if(!corners.every(corner=>points.some(point=>same(corner,point)))||
     first[0]![left.axis]!==second[0]![left.axis]||first[3]![left.axis]!==second[3]![left.axis])return refuse("spline-trim");
  return direction(cross(vector(base,first[3]!),gap));
 }

 const solid=entity(item,"IFCADVANCEDBREP",1),shell=get(solid.args[0],"IFCCLOSEDSHELL",1);
 const faces=new Map<bigint,{ring:Ring;normal:Direction}>();
 for(const faceRef of list(shell.args[0],6)){
  control.signal?.throwIfAborted();
  const face=get(faceRef,"IFCADVANCEDFACE",3);
  if(faces.has(face.id))return refuse("duplicate-face");
  const bound=get(list(face.args[0],1)[0],"IFCFACEOUTERBOUND",2),loop=get(bound.args[0],"IFCEDGELOOP",1);
  const orientation=bool(bound.args[1]),segments=list(loop.args[0],4).map(value=>{
   const oriented=get(value,"IFCORIENTEDEDGE",4),row=edge(oriented.args[2]),forward=bool(oriented.args[3])===orientation;
   row.uses.push(forward?1:-1);
   return forward?[row.edge.start,row.edge.end] as const:[row.edge.end,row.edge.start] as const;
  });
  if(!orientation)segments.reverse();
  if(segments.some(([,end],i)=>end!==segments[(i+1)%4]![0]))return refuse("loop");
  const ring=segments.map(row=>row[0]) as Ring,points=ring.map(id=>vertices.get(id)!);
  if(new Set(ring).size!==4)return refuse("ring");
  const normal=direction(cross(vector(points[0]!,points[1]!),vector(points[0]!,points[2]!)));
  const surface=surfaceNormal(face.args[1],points),sameSense=bool(face.args[2]);
  if(surface.axis!==normal.axis||surface.sign*(sameSense?1:-1)!==normal.sign)return refuse("face-sense");
  faces.set(face.id,{ring,normal});
 }
 if(vertices.size!==8||edges.size!==12||[...edges.values()].some(({uses})=>uses.length!==2||uses[0]===uses[1]))return refuse("shell");
 const limits=axes.map(axis=>[...new Set([...vertices.values()].map(point=>point[axis]))].sort((a,b)=>a<b?-1:1));
 if(limits.some(values=>values.length!==2)||new Set([...vertices.values()].map(point=>point.join(","))).size!==8)return refuse("rectangular-shell");
 const seen=new Set<string>(),nodeIds=[...vertices.keys()],triangles:Point[]=[];
 for(const {ring,normal:{axis,sign}} of faces.values()){
  const expected=limits[axis]![sign===1?1:0]!,side=axis+":"+sign;
  if(seen.has(side)||ring.some(id=>vertices.get(id)![axis]!==expected))return refuse("outward");
  seen.add(side);
  const [a,b,c,d]=ring.map(id=>nodeIds.indexOf(id));
  triangles.push([a!,b!,c!],[a!,c!,d!]);
 }
 const emit=(value:bigint)=>{const n=value<0n?-value:value;return Number((value<0n?"-":"")+(n/unit)+"."+(n%unit).toString().padStart(16,"0"));};
 const world=[...vertices.values()].map(p=>p.map(emit) as Point);
 if(world.some(p=>p.some(v=>!Number.isFinite(v)))||new Set(world.map(p=>p.join(","))).size!==8)return refuse("emission");
 control.signal?.throwIfAborted();
 return {item,shell:shell.id,faces:[...faces.keys()],edges:edges.size,vertices:world,triangles};
}
