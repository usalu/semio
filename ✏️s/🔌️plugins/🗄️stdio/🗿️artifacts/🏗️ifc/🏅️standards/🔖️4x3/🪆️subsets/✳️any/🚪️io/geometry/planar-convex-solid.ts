/** 🧱 Certifies AdvancedBrep shells from authored planes and piecewise-linear edge curves. */
import {hasIfcSolidSourceSize} from "../solid-source-limits.ts";
import type {IfcEntity, IfcValue} from "../../🧬️schema/📸️snapshot/🟦️.ts";
import {IfcExactSolidInput,IfcExactSolidInputError,ifcSolidInputControl} from "./ifc-exact-solid-input.ts";
import {ifcCheckpoint, ifcNumber, type IfcIoControl} from "../step.ts";
import {validateOwnedIfcPreviewSolidSteps} from "../../../../../../📐️geometry/🧊️boolean/🟦️.ts";
import {triangulateRingsSteps,type RingPoint} from "../../../../../../📐️geometry/🕳️rings/🟦️.ts";
import {runIfcIoSteps} from "../control.ts";

type Exact = [bigint,bigint,bigint];
type Point = [number,number,number];
type Edge = {id:bigint;start:bigint;end:bigint;bends:bigint[]};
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
 return (await prepareIfcPlanarConvexSolid(source,request))(item);
}

/** 🧰 Prepares source literals and topology once for convex planar proofs. */
export async function prepareIfcPlanarConvexSolid(source:string,request:IfcIoControl={},owner=new IfcExactSolidInput(source,request)){
 return preparePlanarSolid(source,request,owner,true);
}

/** 🧱 Prepares exact planar faces for an oriented closed solid with optional enclosed cavities. */
export async function prepareIfcPlanarClosedSolid(source:string,request:IfcIoControl,owner:IfcExactSolidInput){
 return preparePlanarSolid(source,request,owner,false);
}

async function preparePlanarSolid(source:string,request:IfcIoControl,owner:IfcExactSolidInput,requireSupportingPlanes:boolean){

 request.signal?.throwIfAborted();
 if(!hasIfcSolidSourceSize(source))return refuse("source-budget");
 const control=ifcSolidInputControl(request);
 const {entities,numeric:coordinates}=await IfcExactSolidInput.read(owner,source,request).catch(error=>{
  if(error instanceof IfcExactSolidInputError)return refuse(error.field==="rank"?"coordinate-rank":"header");
  throw error;
 });
 return async(item:bigint)=>{
  control.signal?.throwIfAborted();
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
  const withVoids=entities.get(item)?.name==="IFCADVANCEDBREPWITHVOIDS";
  const solid=node(item,withVoids?"IFCADVANCEDBREPWITHVOIDS":"IFCADVANCEDBREP",withVoids?2:1);
  const outer=get(solid.args[0],"IFCCLOSEDSHELL",1);
  if(!withVoids)return certifyShell(outer,false);
  if(requireSupportingPlanes)return refuse("non-convex-shell");
  const voids=list(solid.args[1],1,7).map(value=>get(value,"IFCCLOSEDSHELL",1));
  const shellIds=[outer.id,...voids.map(shell=>shell.id)];
  if(new Set(shellIds).size!==shellIds.length)return refuse("duplicate-shell");
  const body=await certifyShell(outer,false),faceIds=new Set(body.faces);
  for(const shell of voids){
   const cavity=await certifyShell(shell,true),offset=body.vertices.length;
   if(cavity.faces.some(face=>faceIds.has(face)))return refuse("duplicate-face");
   for(const face of cavity.faces)faceIds.add(face);
   body.faces.push(...cavity.faces);
   body.vertices.push(...cavity.vertices);
   body.triangles.push(...cavity.triangles.map(triangle=>triangle.map(index=>index+offset) as Point));
   body.triangleFaces.push(...cavity.triangleFaces);
   body.edges+=cavity.edges;
   if(body.vertices.length>128||body.edges>256||body.faces.length>128||
      (body.vertices.length+body.triangles.length)*3>(request.maxValues??10_000_000))return refuse("output-budget");
  }
  await validateClosedShell(body.vertices,body.triangles,control,true);
  return {...body,voidShells:shellIds.slice(1)};

  async function certifyShell(shell:IfcEntity,inward:boolean){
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
   let subdivisions=0;
   function edge(value:IfcValue|undefined){
    const record=get(value,"IFCEDGECURVE",4),old=edges.get(record.id);
    if(old)return old;
    if(edges.size>=256)return refuse("edge-budget");
    const start=vertex(record.args[0]),end=vertex(record.args[1]),sense=boolean(record.args[3]);
    const curve=entities.get(reference(record.args[2])),from=vertexAt(sense?start:end),to=vertexAt(sense?end:start);
    const bends:bigint[]=[];
    if(curve?.name==="IFCPOLYLINE"){
     const polyline=node(curve.id,"IFCPOLYLINE",1);
     const points=list(polyline.args[0],2,32).map(value=>({
      id:reference(value),position:point(value,"IFCCARTESIANPOINT"),
     }));
     if(!same(points[0]!.position,from)||!same(points.at(-1)!.position,to))return refuse("edge-endpoint");
     const direction=vector(from,to);
     const bent=points.some(({position})=>!zero(cross(direction,vector(from,position))));
     if(!bent||requireSupportingPlanes)straight(points.map(point=>point.position));
     else{
      const interior=points.slice(1,-1);
      if(!sense)interior.reverse();
      for(const {id,position} of interior){
       if(vertices.size>=128)return refuse("vertex-budget");
       if(vertices.has(id))return refuse("edge-breakpoint-owner");
       vertices.set(id,position);
       bends.push(id);
      }
      subdivisions+=bends.length;
     }
    }else if(curve?.name==="IFCLINE"){
     const line=node(curve.id,"IFCLINE",2),origin=point(line.args[0],"IFCCARTESIANPOINT");
     const dir=get(line.args[1],"IFCVECTOR",2),direction=point(dir.args[0],"IFCDIRECTION");
     const magnitude=dir.args[1],tangent=vector(from,to);
     if(magnitude?.kind!=="real"&&magnitude?.kind!=="integer")return refuse("edge-direction");
     if(!(magnitude.kind==="integer"?magnitude.value>0n:ifcNumber(magnitude)>0)||!zero(cross(tangent,direction))||inner(tangent,direction)<=0n)return refuse("edge-direction");
     if(!zero(cross(direction,vector(origin,from))))return refuse("edge-line");
    }else return refuse("entity");
    const admitted={edge:{id:record.id,start,end,bends},uses:[] as number[]};
    edges.set(record.id,admitted);
    return admitted;
   }
   function readRing(bound:IfcEntity,edgeIds:Set<bigint>){
    const boundSense=boolean(bound.args[1]),loop=get(bound.args[0],"IFCEDGELOOP",1);
    const parts=list(loop.args[0],3,32).map(value=>get(value,"IFCORIENTEDEDGE",4));
    if(!boundSense)parts.reverse();
    const ring:bigint[]=[];
    let closing:bigint|undefined;
    for(const part of parts){
     if(part.args[0]?.kind!=="derived"||part.args[1]?.kind!=="derived")return refuse("edge-owner");
     const shared=edge(part.args[2]),forward=boolean(part.args[3])===boundSense;
     const start=forward?shared.edge.start:shared.edge.end,end=forward?shared.edge.end:shared.edge.start;
     if(edgeIds.has(shared.edge.id)||closing!==undefined&&closing!==start)return refuse("edge-loop");
     edgeIds.add(shared.edge.id);shared.uses.push(forward?1:-1);
     ring.push(start,...(forward?shared.edge.bends:shared.edge.bends.toReversed()));closing=end;
    }
    if(closing!==ring[0]||new Set(ring).size!==ring.length)return refuse("edge-loop");
    return ring;
   }
   const faces=new Map<bigint,{ids:Set<bigint>;triangles:[bigint,bigint,bigint][];normal:Exact;origin:Exact}>();
   let concave=false,holeCount=0;
   const holeWork={remaining:1_048_576};
   for(const faceRef of list(shell.args[0],4,128)){
    control.signal?.throwIfAborted();
    const face=get(faceRef,"IFCADVANCEDFACE",3);
    if(faces.has(face.id))return refuse("duplicate-face");
    const bounds=list(face.args[0],1,requireSupportingPlanes?1:8).map(value=>{
     const id=reference(value),entry=entities.get(id);
     if(entry?.name!=="IFCFACEOUTERBOUND"&&entry?.name!=="IFCFACEBOUND")return refuse("face-bound");
     return node(id,entry.name,2);
    });
    const marked=bounds.filter(bound=>bound.name==="IFCFACEOUTERBOUND");
    if(marked.length>1)return refuse("face-bound");
    const ordered=marked.length?[marked[0]!,...bounds.filter(bound=>bound!==marked[0])]:bounds;
    const sharedEdges=new Set<bigint>(),rings=ordered.map(bound=>readRing(bound,sharedEdges));
    const all=rings.flat(),ids=new Set(all);
    if(ids.size!==all.length)return refuse("face-bound");
    const plane=get(face.args[1],"IFCPLANE",1),placement=get(plane.args[0],"IFCAXIS2PLACEMENT3D",3);
    const origin=point(placement.args[0],"IFCCARTESIANPOINT");
    const defaultAxes=placement.args[1]?.kind==="unset"&&placement.args[2]?.kind==="unset";
    if(!defaultAxes&&(placement.args[1]?.kind!=="reference"||placement.args[2]?.kind!=="reference"))return refuse("unbound-plane");
    const axis:Exact=defaultAxes?[0n,0n,1n]:point(placement.args[1],"IFCDIRECTION");
    const ref:Exact=defaultAxes?[1n,0n,0n]:point(placement.args[2],"IFCDIRECTION");
    if(zero(cross(axis,ref))||[...ids].some(id=>inner(axis,vector(origin,vertexAt(id)))!==0n))return refuse("unbound-plane");
    const normal=(boolean(face.args[2])?axis:axis.map(value=>-value)) as Exact;
    const area=(a:bigint,b:bigint,c:bigint)=>{
     const start=vertexAt(a);
     return inner(normal,cross(vector(start,vertexAt(b)),vector(start,vertexAt(c))));
    };
    const signedArea=(loop:bigint[])=>{
     let sum=0n;
     for(let i=1;i<loop.length-1;i++)sum+=area(loop[0]!,loop[i]!,loop[i+1]!);
     return sum;
    };
    let outer=0;
    if(!marked.length&&rings.length>1){
     const positive=rings.map(signedArea).flatMap((value,index)=>value>0n?[index]:[]);
     if(positive.length!==1)return refuse("face-bound");
     outer=positive[0]!;
    }
    const ring=rings[outer]!,holes=rings.filter((_,index)=>index!==outer);
    let remainder=signedArea(ring);
    let convex=true;
    for(let i=0;i<ring.length;i++){
     const a=vertexAt(ring[i]!),b=vertexAt(ring[(i+1)%ring.length]!);
     const p=vertexAt(ring[(i+ring.length-1)%ring.length]!),incoming=vector(p,a),outgoing=vector(a,b);
     if(zero(cross(incoming,outgoing))&&inner(incoming,outgoing)<=0n)return refuse("face-winding");
     if(ring.some(id=>inner(normal,cross(outgoing,vector(a,vertexAt(id))))<0n)){
      if(requireSupportingPlanes)return refuse("face-winding");
      convex=false;
     }
    }

    if(remainder<=0n)return refuse("face-winding");
    if(holes.length){
     const triangles=await trimInnerBounds([ring,...holes],vertexAt,area,remainder,holeWork,control);
     holeCount+=holes.length;
     faces.set(face.id,{ids,triangles,normal,origin});
     continue;
    }
    if(!convex){
     concave=true;
     await ifcCheckpoint(control,"certified-concave-face",faces.size+1,128);
     if(!simplePlanarRing(ring,vertexAt,area))return refuse("face-trim");
    }
    const live=[...ring],triangles:[bigint,bigint,bigint][]=[];
    for(let count=live.length;count>3;count--){
     let selected=-1;
     for(let offset=0;offset<count;offset++){
      const i=(offset+1)%count;
      const a=live[(i+count-1)%count]!,b=live[i]!,c=live[(i+1)%count]!,part=area(a,b,c);
      if(part<=0n||part>=remainder)continue;
      const covered=!convex&&live.some(id=>id!==a&&id!==b&&id!==c&&
       area(a,b,id)>=0n&&area(b,c,id)>=0n&&area(c,a,id)>=0n);
      if(!covered){
       triangles.push([a,b,c]);
       remainder-=part;
       selected=i;
       break;
      }
     }
     if(selected<0)return refuse("face-trim");
     live.splice(selected,1);
    }
    const tail:[bigint,bigint,bigint]=[live[0]!,live[1]!,live[2]!];
    if(area(...tail)!==remainder)return refuse("face-trim");
    triangles.push(tail);
    faces.set(face.id,{ids,triangles,normal,origin});
   }
   if(new Set([...vertices.values()].map(point=>point.join(","))).size!==vertices.size)return refuse("coincident-vertices");
   if([...edges.values()].some(({uses})=>uses.length!==2||uses[0]===uses[1]))return refuse("open-shell");
   const euler=vertices.size-(edges.size+subdivisions)+faces.size-holeCount;
   if(euler>2||euler%2!==0||requireSupportingPlanes&&euler!==2)return refuse("shell-topology");
   let coplanar=false,reentrant=false;
   for(const {ids,normal,origin} of faces.values()){
    control.signal?.throwIfAborted();
    for(const [id,point] of vertices){
     if(ids.has(id))continue;
     const distance=inner(normal,vector(origin,point));
     if(inward?distance<0n:distance>0n){
      if(requireSupportingPlanes)return refuse("non-convex-shell");
      reentrant=true;
     }
     if(distance===0n)coplanar=true;
    }
   }
   const emit=(value:bigint)=>{
    const absolute=value<0n?-value:value;
    const whole=absolute/exactUnit,fraction=(absolute%exactUnit).toString().padStart(decimalPlaces,"0");
    return Number((value<0n?"-":"")+whole+"."+fraction);
   };
   const positions:Point[]=[],index=new Map<bigint,number>(),triangles:Point[]=[],triangleFaces:bigint[]=[];
   for(const [id,point] of vertices){
    const mapped=point.map(emit) as Point;
    if(mapped.some(value=>!Number.isFinite(value)))return refuse("coordinate-range");
    index.set(id,positions.length);positions.push(mapped);
   }
   if(new Set(positions.map(point=>point.join(","))).size!==positions.length)return refuse("coordinate-range");
   for(const [face,{triangles:faceTriangles,normal}] of faces){
    const direction=normal.map(Number);
    for(const [one,two,three] of faceTriangles){
     const first=index.get(one)!,middle=index.get(two)!,last=index.get(three)!,a=positions[first]!;
     const u=positions[middle]!.map((value,k)=>value-a[k]!),v=positions[last]!.map((value,k)=>value-a[k]!);
     const divisor=Math.max(...u.map(Math.abs),...v.map(Math.abs));
     if(!(divisor>0)||!Number.isFinite(divisor))return refuse("coordinate-range");
     const [x,y,z]=u.map(value=>value/divisor),[p,q,r]=v.map(value=>value/divisor);
     const dot=(y!*r!-z!*q!)*direction[0]!+(z!*p!-x!*r!)*direction[1]!+(x!*q!-y!*p!)*direction[2]!;
     if(!(dot>0)||!Number.isFinite(dot))return refuse("coordinate-range");
     triangles.push([first,middle,last]);triangleFaces.push(face);
    }
   }
   if((positions.length+triangles.length)*3>(request.maxValues??10_000_000))return refuse("output-budget");
   if(withVoids||coplanar||reentrant||concave||holeCount||subdivisions||euler!==2){
    if(!isSingleClosedShell(triangles,vertices.size))return refuse("disconnected-shell");
    let volume=0n;
    for(const face of faces.values())for(const [a,b,c] of face.triangles)
     volume+=inner(vertexAt(a),cross(vertexAt(b),vertexAt(c)));
    if(inward?volume>=0n:volume<=0n)return refuse(inward?"inward":"outward");
    if(!withVoids)await validateClosedShell(positions,triangles,control,reentrant||concave);
   }
   return {item,shell:shell.id,faces:[...faces.keys()],edges:edges.size,vertices:positions,triangles,triangleFaces};
  }
 };
}

function isSingleClosedShell(triangles:Point[],vertices:number){
 if(!vertices)return false;
 const links=Array.from({length:vertices},()=>[] as number[]);
 for(const [a,b,c] of triangles){
  links[a]!.push(b,c);
  links[b]!.push(a,c);
  links[c]!.push(a,b);
 }
 const seen=new Set<number>(),pending=[0];
 while(pending.length){
  const vertex=pending.pop()!;
  if(seen.has(vertex))continue;
  seen.add(vertex);
  pending.push(...links[vertex]!);
 }
 return seen.size===vertices;
}

/** 🧭 Checks an oriented planar shell with the bounded complete solid kernel. */
async function validateClosedShell(positions:Point[],triangles:Point[],control:IfcIoControl,reentrant:boolean){
 const min=axes.map(axis=>Math.min(...positions.map(point=>point[axis])));
 const span=Math.max(...axes.map(axis=>Math.max(...positions.map(point=>point[axis]))-min[axis]!));
 if(!(span>0)||!Number.isFinite(span))return refuse("coordinate-range");
 const vertices=positions.map(point=>point.map((value,axis)=>(value-min[axis]!)/span) as Point);
 const steps=validateOwnedIfcPreviewSolidSteps({vertices,triangles});
 const limit=1_048_576,phase=reentrant?"certified-reentrant-solid":"certified-coplanar-solid";
 const advance=()=>{
  try{return steps.next();}
  catch(error){
   if(error instanceof Error&&error.message.startsWith("boolean-"))return refuse(reentrant?"reentrant-intersection":"coplanar-intersection");
   throw error;
  }
 };
 const progress=async(completed:number)=>{
  try{await ifcCheckpoint(control,phase,completed,limit);}
  catch(error){control.signal?.throwIfAborted();throw error;}
 };
 let work=0;
 try{
  await progress(0);
  while(!advance().done){
   if(++work>limit)return refuse(reentrant?"reentrant-budget":"coplanar-budget");
   if(work%512===0)await progress(work);
  }
  await progress(limit);
 }finally{steps.return();}
}

/** 📐 Rejects nonadjacent intersections or touches in exact coordinates on the source plane. */
type ExactPointAt=(id:bigint)=>Exact;
type ExactTurn=(a:bigint,b:bigint,c:bigint)=>bigint;

function planarEdgesMeet(a:bigint,b:bigint,c:bigint,d:bigint,point:ExactPointAt,turn:ExactTurn){
 const opposite=(a:bigint,b:bigint)=>a<0n&&b>0n||a>0n&&b<0n;
 const within=(a:bigint,b:bigint,c:bigint)=>{
  const origin=point(a),axis=vector(origin,point(b)),offset=inner(axis,vector(origin,point(c)));
  return offset>=0n&&offset<=inner(axis,axis);
 };
 const ac=turn(a,b,c),ad=turn(a,b,d),ca=turn(c,d,a),cb=turn(c,d,b);
 return opposite(ac,ad)&&opposite(ca,cb)||ac===0n&&within(a,b,c)||ad===0n&&within(a,b,d)||
  ca===0n&&within(c,d,a)||cb===0n&&within(c,d,b);
}

function simplePlanarRing(ring:readonly bigint[],point:ExactPointAt,turn:ExactTurn){
 for(let i=0;i<ring.length;i++){
  const a=ring[i]!,b=ring[(i+1)%ring.length]!;
  for(let j=i+2;j<ring.length;j++){
   if(i===0&&j===ring.length-1)continue;
   const c=ring[j]!,d=ring[(j+1)%ring.length]!;
   if(planarEdgesMeet(a,b,c,d,point,turn))return false;
  }
 }
 return true;
}

/** 📐 Proves authored ring direction and area around the bounded shared ring tessellator. */
async function trimInnerBounds(
 rings:readonly bigint[][],point:(id:bigint)=>Exact,turn:(a:bigint,b:bigint,c:bigint)=>bigint,
 outerArea:bigint,work:{remaining:number},control:IfcIoControl,
){
 let expected=outerArea;
 for(const ring of rings.slice(1)){
  let area=0n;
  for(let i=1;i<ring.length-1;i++)area+=turn(ring[0]!,ring[i]!,ring[i+1]!);
  if(area>=0n)return refuse("inner-winding");
  expected+=area;
 }
 if(expected<=0n||rings.some(ring=>!simplePlanarRing(ring,point,turn)))return refuse("face-hole-trim");
 for(const [i,ring] of rings.entries())for(const other of rings.slice(i+1)){
  for(const [j,a] of ring.entries())for(const [k,c] of other.entries()){
   const b=ring[(j+1)%ring.length]!,d=other[(k+1)%other.length]!;
   if(planarEdgesMeet(a,b,c,d,point,turn))return refuse("face-hole-trim");
  }
 }
 const points=rings.flat(),index=new Map(points.map((id,i)=>[id,i]));
 const center=point(points[0]!),vectors=points.map(id=>vector(center,point(id)));
 const scale=Math.max(...vectors.flatMap(value=>value.map(axis=>Math.abs(Number(axis)))));
 if(!(scale>0)||!Number.isFinite(scale))return refuse("coordinate-range");
 const input=vectors.map(value=>value.map(axis=>Number(axis)/scale) as RingPoint);
 const steps=triangulateRingsSteps(input,rings.map(ring=>ring.map(id=>index.get(id)!)));
 const bounded=function*(){
  try{
   for(;;){
    let step;
    try{step=steps.next();}catch{return refuse("face-hole-trim");}
    if(step.done)return step.value;
    if(--work.remaining<0)return refuse("face-hole-budget");
    yield;
   }
  }finally{steps.return([]);}
 };
 const output=await runIfcIoSteps(bounded(),control,"certified-planar-face-holes");
 if(output.length!==points.length+2*(rings.length-1)-2)return refuse("face-hole-trim");
 const triangles:[bigint,bigint,bigint][]=[];
 let covered=0n;
 for(const [a,b,c] of output){
  const triangle:[bigint,bigint,bigint]=[points[a]!,points[b]!,points[c]!],area=turn(...triangle);
  if(area<=0n)return refuse("face-hole-trim");
  covered+=area;
  triangles.push(triangle);
 }
 if(covered!==expected)return refuse("face-hole-trim");
 return triangles;
}
