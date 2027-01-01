/** 🧱 Certifies a convex AdvancedBrep made of authored planar faces and straight edge curves. */
import type {IfcEntity, IfcValue} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts";
import {IfcStepReader} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step-reader.ts";
import {prepareIfcStepSource} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step-source.ts";
import {parseIfc4x3Step, type IfcIoControl} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";

type Exact = [bigint,bigint,bigint];
type Point = [number,number,number];
type Edge = {id:bigint;start:bigint;end:bigint};
const axes = [0,1,2] as const;
const decimalPlaces = 16;
const exactUnit = 10n ** BigInt(decimalPlaces);
const zero = (value:Exact)=>value.every(axis=>axis===0n);
const same = (left:Exact,right:Exact)=>axes.every(i=>left[i]===right[i]);
const vector = (start:Exact,end:Exact):Exact=>[end[0]-start[0],end[1]-start[1],end[2]-start[2]];
const inner = (left:Exact,right:Exact)=>left[0]*right[0]+left[1]*right[1]+left[2]*right[2];
const cross = (left:Exact,right:Exact):Exact=>[
 left[1]*right[2]-left[2]*right[1],left[2]*right[0]-left[0]*right[2],left[0]*right[1]-left[1]*right[0],
];
const refuse = (cause:string):never=>{throw new Error("ifc.brep.planar-convex."+cause);};

function exactDecimal(token:string):bigint|undefined{
 const parts=/^([+-]?)([0-9]{1,32})(?:\.([0-9]{0,64})(?:[Ee]([+-]?[0-9]{1,3}))?)?$/u.exec(token);
 if(!parts)return;
 const fraction=parts[3]??"",shift=decimalPlaces+Number(parts[4]??0)-fraction.length;
 if(Math.abs(shift)>64)return;
 const signed=(parts[1]==="-"?-1n:1n)*BigInt(parts[2]!+fraction),factor=10n**BigInt(Math.abs(shift));
 if(shift>=0)return signed*factor;
 if(signed%factor===0n)return signed/factor;
}

async function exactCoordinates(source:string,control:IfcIoControl){
 const reader=new IfcStepReader(await prepareIfcStepSource(source,control),control);
 const found=new Map<bigint,Exact>();
 await reader.take("ISO-10303-21");await reader.take(";");await reader.take("HEADER");await reader.take(";");
 for(const label of ["FILE_DESCRIPTION","FILE_NAME","FILE_SCHEMA"]){
  if(await reader.word()!==label)return refuse("header");
  await reader.args();await reader.take(";");
 }
 await reader.take("ENDSEC");await reader.take(";");await reader.take("DATA");await reader.take(";");
 while(!await reader.is("ENDSEC")){
  const id=await reader.id();await reader.take("=");
  if(await reader.is("(")){await reader.skipStatementTail("planar-convex");continue;}
  const name=await reader.word();
  if(name!=="IFCCARTESIANPOINT"&&name!=="IFCDIRECTION"){await reader.skipStatementTail("planar-convex");continue;}
  await reader.take("(");await reader.take("(");
  const values:(bigint|undefined)[]=[];
  for(;;){
   if(values.length===3)return refuse("coordinate-rank");
   await reader.skip();const from=reader.at;
   await reader.value(2);
   values.push(exactDecimal(reader.text.slice(from,reader.at)));
   if(!await reader.is(","))break;
   await reader.take(",");
  }
  await reader.take(")");await reader.take(")");await reader.take(";");
  if(values.length===3&&values.every(x=>x!==undefined))found.set(id,values as Exact);
 }
 return found;
}

function reference(value:IfcValue|undefined){
 if(value?.kind!=="reference")return refuse("reference");
 return value.value;
}
function list(value:IfcValue|undefined,min:number,max:number){
 if(value?.kind!=="aggregate"||value.value.length<min||value.value.length>max)return refuse("aggregate");
 return value.value;
}
function boolean(value:IfcValue|undefined){
 if(value?.kind!=="enum"||value.value!=="T"&&value.value!=="F")return refuse("orientation");
 return value.value==="T";
}
function straight(points:Exact[]){
 const first=points[0]!,last=points.at(-1)!,flow=vector(first,last),length=inner(flow,flow);
 if(length===0n)return refuse("curved-edge");
 let previous=0n;
 for(const point of points){
  const step=vector(first,point),offset=inner(step,flow);
  if(!zero(cross(flow,step))||offset<previous||offset>length)return refuse("curved-edge");
  previous=offset;
 }
}

/** 🪨 Returns a triangulated solid after exact face, curve, incidence and half-space checks. */
export async function certifyIfcPlanarConvexSolid(source:string,item:bigint,request:IfcIoControl={}){
 request.signal?.throwIfAborted();
 if(source.length>250000||new TextEncoder().encode(source).length>250000)return refuse("source-budget");
 const control={...request,maxEntities:Math.min(4096,request.maxEntities??4096),maxValues:Math.min(65536,request.maxValues??65536),batchSize:128};
 const snapshot=await parseIfc4x3Step(source,control),coordinates=await exactCoordinates(source,control);
 const entities=new Map(snapshot.entities.map(row=>[row.id,row]));
 const node=(id:bigint,name:string,arity:number):IfcEntity=>{
  const entity=entities.get(id);
  if(entity?.name!==name||entity.args.length!==arity||entity.complex?.length)return refuse("entity");
  return entity;
 };
 const get=(value:IfcValue|undefined,name:string,arity:number)=>node(reference(value),name,arity);
 const point=(value:IfcValue|undefined,name:string):Exact=>{
  const id=get(value,name,1).id,position=coordinates.get(id);
  if(!position)return refuse("exact-coordinate");
  return position;
 };
 const vertices=new Map<bigint,Exact>(),edges=new Map<bigint,{edge:Edge;uses:number[]}>();
 const vertex=(value:IfcValue|undefined)=>{
  const found=get(value,"IFCVERTEXPOINT",1);
  if(!vertices.has(found.id)){
   if(vertices.size>=128)return refuse("vertex-budget");
   vertices.set(found.id,point(found.args[0],"IFCCARTESIANPOINT"));
  }
  return found.id;
 };
 const vertexAt=(id:bigint)=>vertices.get(id)!;
 function edge(value:IfcValue|undefined){
  const record=get(value,"IFCEDGECURVE",4),old=edges.get(record.id);
  if(old)return old;
  if(edges.size>=256)return refuse("edge-budget");
  const start=vertex(record.args[0]),end=vertex(record.args[1]),sense=boolean(record.args[3]);
  const polyline=get(record.args[2],"IFCPOLYLINE",1);
  const points=list(polyline.args[0],2,32).map(item=>point(item,"IFCCARTESIANPOINT"));
  if(!same(points[0]!,vertexAt(sense?start:end))||!same(points.at(-1)!,vertexAt(sense?end:start)))return refuse("edge-endpoint");
  straight(points);
  const admitted={edge:{id:record.id,start,end},uses:[] as number[]};
  edges.set(record.id,admitted);
  return admitted;
 }
 const solid=node(item,"IFCADVANCEDBREP",1),shell=get(solid.args[0],"IFCCLOSEDSHELL",1);
 const faces=new Map<bigint,{ids:Set<bigint>;ring:bigint[];normal:Exact;origin:Exact}>();
 for(const faceRef of list(shell.args[0],4,128)){
  control.signal?.throwIfAborted();
  const face=get(faceRef,"IFCADVANCEDFACE",3);
  if(faces.has(face.id))return refuse("duplicate-face");
  const bound=get(list(face.args[0],1,1)[0],"IFCFACEOUTERBOUND",2),boundSense=boolean(bound.args[1]);
  const loop=get(bound.args[0],"IFCEDGELOOP",1);
  const parts=list(loop.args[0],3,32).map(value=>get(value,"IFCORIENTEDEDGE",4));
  if(!boundSense)parts.reverse();
  const ring:bigint[]=[],edgeIds=new Set<bigint>();
  let closing:bigint|undefined;
  for(const part of parts){
   if(part.args[0]?.kind!=="derived"||part.args[1]?.kind!=="derived")return refuse("edge-owner");
   const shared=edge(part.args[2]),forward=boolean(part.args[3])===boundSense;
   const start=forward?shared.edge.start:shared.edge.end,end=forward?shared.edge.end:shared.edge.start;
   if(edgeIds.has(shared.edge.id)||closing!==undefined&&closing!==start)return refuse("edge-loop");
   edgeIds.add(shared.edge.id);shared.uses.push(forward?1:-1);
   ring.push(start);closing=end;
  }
  const ids=new Set(ring);
  if(closing!==ring[0]||ids.size!==ring.length)return refuse("edge-loop");
  const plane=get(face.args[1],"IFCPLANE",1),placement=get(plane.args[0],"IFCAXIS2PLACEMENT3D",3);
  const origin=point(placement.args[0],"IFCCARTESIANPOINT"),axis=point(placement.args[1],"IFCDIRECTION"),ref=point(placement.args[2],"IFCDIRECTION");
  if(zero(axis)||zero(ref)||inner(axis,ref)!==0n||ring.some(id=>inner(axis,vector(origin,vertexAt(id)))!==0n))return refuse("unbound-plane");
  const normal=(boolean(face.args[2])?axis:axis.map(value=>-value)) as Exact;
  for(let i=0;i<ring.length;i++){
   const a=vertexAt(ring[i]!),b=vertexAt(ring[(i+1)%ring.length]!);
   if(ring.some((id,j)=>j!==i&&j!==(i+1)%ring.length&&inner(normal,cross(vector(a,b),vector(a,vertexAt(id))))<=0n))return refuse("face-winding");
  }
  faces.set(face.id,{ids,ring,normal,origin});
 }
 if(new Set([...vertices.values()].map(point=>point.join(","))).size!==vertices.size)return refuse("coincident-vertices");
 if([...edges.values()].some(({uses})=>uses.length!==2||uses[0]===uses[1]))return refuse("open-shell");
 if(vertices.size-edges.size+faces.size!==2)return refuse("shell-topology");
 for(const {ids,normal,origin} of faces.values()){
  control.signal?.throwIfAborted();
  if([...vertices].some(([id,point])=>!ids.has(id)&&inner(normal,vector(origin,point))>=0n))return refuse("non-convex-shell");
 }
 const emit=(value:bigint)=>{
  const absolute=value<0n?-value:value;
  const whole=absolute/exactUnit,fraction=(absolute%exactUnit).toString().padStart(decimalPlaces,"0");
  return Number((value<0n?"-":"")+whole+"."+fraction);
 };
 const positions:Point[]=[],index=new Map<bigint,number>(),triangles:Point[]=[];
 for(const [id,point] of vertices){
  const mapped=point.map(emit) as Point;
  if(mapped.some(value=>!Number.isFinite(value)))return refuse("coordinate-range");
  index.set(id,positions.length);positions.push(mapped);
 }
 if(new Set(positions.map(point=>point.join(","))).size!==positions.length)return refuse("coordinate-range");
 for(const {ring,normal} of faces.values()){
  const first=index.get(ring[0]!)!,a=positions[first]!,direction=normal.map(Number);
  for(let i=1;i<ring.length-1;i++){
   const middle=index.get(ring[i]!)!,last=index.get(ring[i+1]!)!;
   const u=positions[middle]!.map((value,k)=>value-a[k]!),v=positions[last]!.map((value,k)=>value-a[k]!);
   const divisor=Math.max(...u.map(Math.abs),...v.map(Math.abs));
   if(!(divisor>0)||!Number.isFinite(divisor))return refuse("coordinate-range");
   const [x,y,z]=u.map(value=>value/divisor),[p,q,r]=v.map(value=>value/divisor);
   const dot=(y!*r!-z!*q!)*direction[0]!+(z!*p!-x!*r!)*direction[1]!+(x!*q!-y!*p!)*direction[2]!;
   if(!(dot>0)||!Number.isFinite(dot))return refuse("coordinate-range");
   triangles.push([first,middle,last]);
  }
 }
 if((positions.length+triangles.length)*3>(request.maxValues??10_000_000))return refuse("output-budget");
 return {item,shell:shell.id,faces:[...faces.keys()],edges:edges.size,vertices:positions,triangles};
}
