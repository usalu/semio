/** 🧵 Tessellates the preview surface of connected native IFC indexed swept disks. */
import type {IfcEntity,IfcValue} from "../../🧬️schema/📸️snapshot/🟦️.ts";
import {IfcStepError,type IfcIoSteps} from "../control.ts";
import {ifcNumber} from "../step.ts";
import {ifcMatrixOrientation} from "../orientation.ts";
import {ifcAggregate,ifcTransform,type IfcGeometryGraph,type IfcMatrix,type IfcTriangleMesh} from "../geometry.ts";
import {ifcGeometryEntity as exact,ifcGeometryFieldSteps as field} from "./source.ts";
import {ifcCircleSegments,type IfcCurveSampling} from "./control.ts";
import {ifcArrayMeshWriterFactory} from "./mesh-writer.ts";
import {ifcCircularArc,type CurvePoint3 as Point,type IfcCircularArc} from "./circular-arc.ts";

interface Sample {center:Point;tangent:Point;outgoing?:Point}
interface Segment {start:Point;end:Point;middle?:Point;arc?:IfcCircularArc}
type Mesh=Pick<IfcTriangleMesh,"positions"|"indices">;

const add=(a:Point,b:Point):Point=>[a[0]+b[0],a[1]+b[1],a[2]+b[2]];
const sub=(a:Point,b:Point):Point=>[a[0]-b[0],a[1]-b[1],a[2]-b[2]];
const scaleBy=(a:Point,k:number):Point=>[a[0]*k,a[1]*k,a[2]*k];
const dot=(a:Point,b:Point):number=>a[0]*b[0]+a[1]*b[1]+a[2]*b[2];
const cross=(a:Point,b:Point):Point=>[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]];
const norm=(a:Point):number=>Math.hypot(...a);
const refuse=(message:string):never=>{throw new IfcStepError("geometry.swept-path",message);};

function normalized(point:Point):Point {
  const size=norm(point);
  if(!Number.isFinite(size)||size<=0)return refuse("Swept disk requires a finite nonzero geometric direction");
  const unit=point.map(value=>value/size) as Point;
  if(unit.some(value=>!Number.isFinite(value)))refuse("Swept disk direction exceeds represented precision");
  return unit;
}

function tangent(arc:IfcCircularArc,angle:number):Point {
  return add(scaleBy(arc.radial,-Math.sin(angle)),scaleBy(arc.transverse,Math.cos(angle)));
}

function* segments(graph:IfcGeometryGraph,curve:IfcEntity,indices:readonly IfcValue[],limit:number):IfcIoSteps<Segment[]> {
  const list=graph.ref(yield* field(graph,curve,"IFCINDEXEDPOLYCURVE","Points"));
  exact(list,["IFCCARTESIANPOINTLIST3D"]);
  const rows=ifcAggregate(yield* field(graph,list,"IFCCARTESIANPOINTLIST3D","CoordList"));
  const self=yield* field(graph,curve,"IFCINDEXEDPOLYCURVE","SelfIntersect");
  if(rows.length<3||rows.length>limit||indices.length>limit||self.kind!=="unset"&&(self.kind!=="enum"||self.value!=="F"))
    refuse("The indexed sweep requires bounded 3D coordinates and no authored self-intersection");
  const points:Point[]=[];
  for(const row of rows){
    yield;
    const tuple=ifcAggregate(row);
    if(tuple.length!==3)return refuse("The indexed sweep requires 3D point coordinates");
    const point=tuple.map(ifcNumber) as Point;
    if(point.some(value=>!Number.isFinite(value)))return refuse("The indexed sweep requires finite point coordinates");
    points.push(point);
  }
  const cursor=(value:IfcValue):number=>{
    if(value.kind!=="integer"||value.value<1n||value.value>BigInt(points.length))return refuse("Indexed sweep coordinate reference out of range");
    return Number(value.value)-1;
  };
  const path:Segment[]=[];
  let first:number|undefined,last:number|undefined;
  for(const segment of indices){
    yield;
    if(segment.kind!=="typedValue"||segment.value.items.length!==1||!["IFCLINEINDEX","IFCARCINDEX"].includes(segment.value.name))
      return refuse("The indexed sweep requires line or circular arc index segments");
    const entries=ifcAggregate(segment.value.items[0]),arc=segment.value.name==="IFCARCINDEX";
    if(arc?entries.length!==3:entries.length<2||path.length+entries.length-1>limit)
      return refuse("The indexed sweep has invalid segment cardinality");
    const start=cursor(entries[0]!);
    if(last!==undefined&&start!==last)return refuse("Indexed sweep segments must connect by source point identity");
    first??=start;
    if(arc){
      const a=points[start]!,mid=points[cursor(entries[1]!)]!;
      last=cursor(entries[2]!);
      const b=points[last]!,circle=ifcCircularArc(a,mid,b);
      if(!circle)return refuse("The indexed sweep has an unrepresentable circular arc");
      path.push({start:a,end:b,middle:mid,arc:circle});
    }else{
      let previous=start;
      for(let j=1;j<entries.length;j++){
        yield;
        last=cursor(entries[j]!);
        if(last===previous)return refuse("An indexed sweep line requires distinct point indices");
        path.push({start:points[previous]!,end:points[last]!});
        previous=last;
      }
    }
    if(path.length>limit)return refuse("The indexed sweep exceeds the original curve grant");
  }
  if(first===last||!path.length||norm(sub(path[0]!.start,path.at(-1)!.end))===0)return refuse("The indexed sweep requires distinct open endpoints");
  return path;
}

function* sampledPath(path:Segment[],radius:number,metres:number,rounding:number,policy:IfcCurveSampling,ringsLimit:number):IfcIoSteps<Sample[]> {
  const samples:Sample[]=[];
  const append=(center:Point,tangent:Point)=>{
    if(samples.length>=ringsLimit)return refuse("The indexed sweep exceeds its original sample grant");
    samples.push({center,tangent});
  };
  for(const {start,end,middle,arc} of path){
    yield;
    const direction=arc?tangent(arc,0):normalized(sub(end,start));
    const previous=samples.at(-1);
    if(previous){
      const agreement=dot(previous.tangent,direction);
      if(agreement<Math.cos(Math.PI/36))return refuse("The indexed sweep miter exceeds its represented join range");
      previous.outgoing=direction;
    }else append(start,direction);
    if(!arc||!middle){
      if(norm(sub(end,start))<=radius)return refuse("The swept disk requires lines longer than its radius");
      append(end,direction);
      continue;
    }
    if(!(arc.radius>radius))return refuse("The authored arc radius must be larger than the swept disk radius");
    const residual=Math.max(...[start,middle,end].map(point=>Math.max(
      Math.abs(norm(sub(point,arc.center))-arc.radius),
      Math.abs(dot(sub(point,start),arc.normal)),
    )));
    const magnitude=Math.max(arc.radius,...[start,middle,end,arc.center].map(norm));
    const fitError=metres*(residual+magnitude*512*Number.EPSILON/arc.conditioning);
    if(!(fitError<=rounding))return refuse("The authored circle exceeds the swept surface rounding allowance");
    const full=ifcCircleSegments((arc.radius+radius)*metres,policy);
    for(const [a,b,explicit] of [[0,arc.middle,middle],[arc.middle,arc.finish,end]] as const){
      const n=Math.max(1,Math.ceil(full*(b-a)/(2*Math.PI)));
      if(samples.length+n>ringsLimit)return refuse("The indexed sweep exceeds its original tessellation grant");
      for(let i=1;i<=n;i++){
        yield;
        const angle=i===n?b:a+(b-a)*i/n;
        const center=i===n?explicit:add(arc.center,add(scaleBy(arc.radial,arc.radius*Math.cos(angle)),scaleBy(arc.transverse,arc.radius*Math.sin(angle))));
        append(center,tangent(arc,angle));
      }
    }
  }
  return samples;
}

function validFace(a:Point,b:Point,c:Point):boolean {
  const u=sub(b,a),v=sub(c,a),lengthU=norm(u),lengthV=norm(v);
  return Number.isFinite(lengthU)&&Number.isFinite(lengthV)&&lengthU>0&&lengthV>0&&
    norm(cross(scaleBy(u,1/lengthU),scaleBy(v,1/lengthV)))>128*Number.EPSILON;
}

/** 🏗️ Returns a sampled, bounded native bent sweep when the Directrix has indexed arc segments. */
export function* ifcIndexedBentSweepSteps(graph:IfcGeometryGraph,solid:IfcEntity,world:IfcMatrix,scale:number,policy:IfcCurveSampling,limit:number):IfcIoSteps<Mesh|undefined> {
  const read=(name:string)=>field(graph,solid,"IFCSWEPTDISKSOLID",name);
  const curve=graph.ref(yield* read("Directrix"));
  if(curve.name!=="IFCINDEXEDPOLYCURVE")return;
  exact(curve,["IFCINDEXEDPOLYCURVE"]);
  const value=yield* field(graph,curve,"IFCINDEXEDPOLYCURVE","Segments");
  if(value.kind==="unset")return;
  const indices=ifcAggregate(value);
  let bent=false;
  for(const segment of indices){yield;if(segment.kind==="typedValue"&&segment.value.name==="IFCARCINDEX"){bent=true;break;}}
  if(!bent)return;
  for(const name of ["InnerRadius","StartParam","EndParam"]){
    if((yield* read(name)).kind!=="unset")return refuse("A bent sweep requires an untrimmed solid disk without a bore");
  }
  const radius=ifcNumber(yield* read("Radius"));
  const worldNorm=Math.hypot(world[0],world[1],world[2],world[4],world[5],world[6],world[8],world[9],world[10]),metres=worldNorm*scale;
  if(!(radius>0)||!Number.isFinite(radius*metres)||radius*metres<2**-1022||!(scale>0)||!Number.isFinite(scale)||!ifcMatrixOrientation(world))
    return refuse("A bent sweep requires a finite positive radius and nonsingular placed units");
  const representedRadius=radius*metres;
  const rounding=Math.min(representedRadius,Math.max(representedRadius*policy.relativeChordError,policy.absoluteChordErrorMetres))/8;
  const translation=scale*Math.hypot(world[12],world[13],world[14]);
  if(!(rounding>0)||!(translation*64*Number.EPSILON<=rounding))
    return refuse("The mapped coordinates exceed the swept surface rounding allowance");
  const sides=ifcCircleSegments(representedRadius,policy),ringsLimit=Math.min(policy.maxSegments+1,Math.floor((limit+6)/(sides*9)));
  if(ringsLimit<2)return refuse("The original mesh grant cannot hold a bent disk");
  const path=yield* segments(graph,curve,indices,policy.maxSegments);
  const rings=yield* sampledPath(path,radius,metres,rounding,policy,ringsLimit);
  const last=(rings.length-1)*sides,writer=ifcArrayMeshWriterFactory(limit)(rings.length*sides,last*2+2*(sides-2));
  const points:Point[]=[],rim:Point[]=[];
  for(let i=0;i<sides;i++){yield;const angle=2*Math.PI*i/sides;rim.push([Math.cos(angle),Math.sin(angle),0]);}
  let axis:Point|undefined;
  try {
    for(const {center,tangent:incoming,outgoing} of rings){
      yield;
      if(!((translation+metres*(norm(center)+radius))*64*Number.EPSILON<=rounding))
        return refuse("The sampled coordinates exceed the swept surface rounding allowance");
      const normal=outgoing?normalized(add(incoming,outgoing)):incoming;
      const initial:Point=Math.abs(normal[2])<0.9?[0,0,1]:[0,1,0];
      axis=axis?normalized(sub(axis,scaleBy(normal,dot(axis,normal)))):normalized(cross(initial,normal));
      const other=cross(normal,axis);
      const bend=outgoing?sub(incoming,outgoing):undefined,stretch=bend&&norm(bend)>1e-12?normalized(bend):undefined;
      const enlargement=stretch?1/dot(normal,incoming)-1:0;
      for(const [x,y] of rim){
        yield;
        let offset=add(scaleBy(axis,x*radius),scaleBy(other,y*radius));
        if(stretch)offset=add(offset,scaleBy(stretch,dot(stretch,offset)*enlargement));
        const point=scaleBy(ifcTransform(world,add(center,offset)),scale);
        writer.point(points.length,...point);
        points.push(point);
      }
    }
    let index=0;
    const face=(a:number,b:number,c:number)=>{
      if(!validFace(points[a]!,points[b]!,points[c]!))refuse("A curved sweep triangle collapses at represented precision");
      writer.triangle(index++,a,b,c);
    };
    for(let i=1;i<sides-1;i++){yield;face(0,i+1,i);face(last,last+i,last+i+1);}
    for(let offset=0;offset<last;offset+=sides){
      for(let i=0;i<sides;i++){
        yield;
        const a=offset+i,b=offset+(i+1)%sides;
        face(a,b,b+sides);
        face(a,b+sides,a+sides);
      }
    }
    return writer.finish();
  }finally{writer.close();}
}
