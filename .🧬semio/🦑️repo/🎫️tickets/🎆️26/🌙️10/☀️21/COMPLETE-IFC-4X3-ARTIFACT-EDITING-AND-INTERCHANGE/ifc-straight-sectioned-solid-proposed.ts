/** 📐 Projects a constant native section along a straight horizontal IFC directrix. */
import type {IfcEntity,IfcValue} from "../../🧬️schema/📸️snapshot/🟦️.ts";
import {IfcStepError,type IfcIoSteps} from "../control.ts";
import {ifcNumber} from "../step.ts";
import {ifcAggregate,ifcMultiply,ifcTransform,type IfcGeometryGraph,type IfcMatrix,type IfcTriangleMesh} from "../geometry.ts";
import {ifcGeometryEntity as exact} from "./source.ts";
import {ifcIndexedProfileSteps} from "./indexed-profile.ts";
import type {IfcCurveSampling} from "./control.ts";
import {ifcArrayMeshWriterFactory} from "./mesh-writer.ts";
import {triangulateRingsSteps,type RingPoint} from "../../../../../../📐️geometry/🕳️rings/🟦️.ts";

const refuse=(reason:string):never=>{throw new IfcStepError("geometry.sectioned-solid",reason);};

function cartesian(graph:IfcGeometryGraph,ref:IfcValue,dimension:2|3):RingPoint {
  const point=graph.ref(ref);
  exact(point,["IFCCARTESIANPOINT"]);
  const coordinates=ifcAggregate(point.args[0]);
  if(coordinates.length!==dimension)refuse("Sectioned solids require explicit directrix and profile point dimensions");
  return [ifcNumber(coordinates[0]),ifcNumber(coordinates[1]),dimension===3?ifcNumber(coordinates[2]):0];
}

function station(graph:IfcGeometryGraph,placement:IfcValue,directrix:IfcEntity):number {
  const axes=graph.ref(placement);
  exact(axes,["IFCAXIS2PLACEMENTLINEAR"]);
  if(axes.args[1]?.kind!=="unset"||axes.args[2]?.kind!=="unset")refuse("Only the native default transverse section axes are supported");
  const point=graph.ref(axes.args[0]);
  exact(point,["IFCPOINTBYDISTANCEEXPRESSION"]);
  const value=point.args[0];
  if(value?.kind!=="typedValue"||value.value.name!=="IFCLENGTHMEASURE"||value.value.items.length!==1)
    return refuse("A length-valued section distance is required");
  if(point.args.slice(1,4).some(v=>v.kind!=="unset"&&ifcNumber(v)!==0)||graph.ref(point.args[4]).id!==directrix.id)
    refuse("The section location must use the same directrix without offsets");
  return ifcNumber(value.value.items[0]);
}

function* profilePoints(graph:IfcGeometryGraph,profile:IfcEntity,frame:IfcMatrix,scale:number,policy:IfcCurveSampling,limit:number):IfcIoSteps<RingPoint[]> {
  exact(profile,["IFCARBITRARYCLOSEDPROFILEDEF"]);
  const kind=profile.args[0];
  if(kind?.kind!=="enum"||kind.value!=="AREA")refuse("A closed area section is required");
  const curve=graph.ref(profile.args[2]);
  if(curve.name==="IFCINDEXEDPOLYCURVE")return yield* ifcIndexedProfileSteps(graph,curve,frame,scale,policy,limit);
  if(curve.name!=="IFCPOLYLINE")return refuse("An authored polyline or indexed closed profile is required");
  exact(curve,["IFCPOLYLINE"]);
  const points=ifcAggregate(curve.args[0]);
  if(points.length<4||points.length-1>policy.maxSegments||18*(points.length-1)-12>limit)
    refuse("The closed section profile exceeds its point or mesh grant");
  const result:RingPoint[]=[];
  for(const ref of points){yield;result.push(cartesian(graph,ref,2));}
  const last=result.pop()!,first=result[0]!;
  if(last[0]!==first[0]||last[1]!==first[1])refuse("The native polyline section must close exactly");
  return result;
}

function* counterclockwise(points:readonly RingPoint[]):IfcIoSteps<number[]> {
  const first=points[0]!;
  let extent=0,area=0;
  for(const [x,y] of points){yield;extent=Math.max(extent,Math.abs(x-first[0]),Math.abs(y-first[1]));}
  if(!(extent>0)||!Number.isFinite(extent))refuse("The section has no finite two-dimensional extent");
  for(let i=0;i<points.length;i++){
    yield;
    const a=points[i]!,b=points[(i+1)%points.length]!;
    area+=(a[0]-first[0])/extent*((b[1]-first[1])/extent)-(b[0]-first[0])/extent*((a[1]-first[1])/extent);
  }
  if(!Number.isFinite(area)||area===0)refuse("The section profile has no finite signed area");
  return Array.from({length:points.length},(_,i)=>area>0?i:points.length-i-1);
}

function triangleIsRepresentable(a:RingPoint,b:RingPoint,c:RingPoint):boolean {
  const ab=b.map((n,i)=>n-a[i]!),ac=c.map((n,i)=>n-a[i]!);
  const u=Math.max(...ab.map(Math.abs)),v=Math.max(...ac.map(Math.abs));
  if(!Number.isFinite(u)||!Number.isFinite(v)||u===0||v===0)return false;
  const [x,y,z]=ab.map(n=>n/u),[a1,b1,c1]=ac.map(n=>n/v);
  return x!*b1!-y!*a1!==0||y!*c1!-z!*b1!==0||z!*a1!-x!*c1!==0;
}

/** 🏗️ Sweeps explicitly repeated sections without inventing interpolation or curved alignment. */
export function* ifcStraightSectionedSolidSteps(graph:IfcGeometryGraph,item:IfcEntity,world:IfcMatrix,scale:number,policy:IfcCurveSampling,limit:number):IfcIoSteps<Pick<IfcTriangleMesh,"positions"|"indices">> {
  exact(item,["IFCSECTIONEDSOLIDHORIZONTAL"]);
  const directrix=graph.ref(item.args[0]);
  if(directrix.name!=="IFCPOLYLINE")refuse("The sectioned solid requires a straight two-point horizontal polyline directrix");
  exact(directrix,["IFCPOLYLINE"]);
  const refs=ifcAggregate(directrix.args[0]);
  if(refs.length!==2)refuse("The sectioned solid requires exactly two directrix points");
  const from=cartesian(graph,refs[0]!,3),to=cartesian(graph,refs[1]!,3),dx=to[0]-from[0],dy=to[1]-from[1],length=Math.hypot(dx,dy);
  if(from[2]!==to[2]||!(length>0)||!Number.isFinite(length)||!(scale>0)||!Number.isFinite(scale))
    refuse("Finite horizontal coordinates and positive length units are required");
  const profiles=ifcAggregate(item.args[1]),placements=ifcAggregate(item.args[2]);
  if(profiles.length<2||profiles.length!==placements.length||profiles.length>limit)
    refuse("The sectioned solid requires matching profile and station rosters");
  const profile=graph.ref(profiles[0]);
  let first=0,last=-Infinity;
  for(let i=0;i<profiles.length;i++){
    yield;
    const at=station(graph,placements[i]!,directrix);
    if(graph.ref(profiles[i]).id!==profile.id||at<0||at>length||at<=last)
      refuse("Constant profiles require increasing stations on their declared straight directrix");
    if(i===0)first=at;
    last=at;
  }
  const x=dx/length,y=dy/length;
  const local:IfcMatrix=[-y,x,0,0,0,0,1,0,x,y,0,0,from[0],from[1],from[2],1];
  const frame=ifcMultiply(world,local);
  const points=yield* profilePoints(graph,profile,frame,scale,policy,limit);
  const ring=yield* counterclockwise(points),caps=yield* triangulateRingsSteps(points,[ring]),size=points.length;
  const writer=ifcArrayMeshWriterFactory(limit)(size*2,caps.length*2+size*2);
  const vertices:RingPoint[]=[];
  try{
    for(const depth of [first,last])for(const point of points){
      yield;
      const at=ifcTransform(frame,[point[0],point[1],depth]).map(n=>n*scale) as RingPoint;
      writer.point(vertices.length,...at);
      vertices.push(at);
    }
    let index=0;
    const triangle=(a:number,b:number,c:number)=>{
      if(!triangleIsRepresentable(vertices[a]!,vertices[b]!,vertices[c]!))refuse("A section triangle collapses at represented precision");
      writer.triangle(index++,a,b,c);
    };
    for(const [a,b,c] of caps){yield;triangle(a,c,b);triangle(a+size,b+size,c+size);}
    for(let i=0;i<ring.length;i++){
      yield;
      const a=ring[i]!,b=ring[(i+1)%ring.length]!;
      triangle(a,b,b+size);
      triangle(a,b+size,a+size);
    }
    return writer.finish();
  }finally{writer.close();}
}
