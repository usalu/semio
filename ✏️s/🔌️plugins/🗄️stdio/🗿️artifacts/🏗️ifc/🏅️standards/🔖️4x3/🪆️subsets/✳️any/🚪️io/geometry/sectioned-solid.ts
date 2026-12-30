/** 📐 Projects native sections along a straight horizontal IFC directrix. */
import {ifcPlanarCollinear} from "./planar-collinearity.ts";
import type {IfcEntity,IfcValue} from "../../🧬️schema/📸️snapshot/🟦️.ts";
import {IfcStepError,type IfcIoSteps} from "../control.ts";
import {ifcNumber} from "../step.ts";
import {ifcAggregate,ifcMultiply,ifcTransform,type IfcGeometryGraph,type IfcMatrix,type IfcTriangleMesh} from "../geometry.ts";
import {ifcGeometryEntity as exact,ifcGeometryFieldSteps as field} from "./source.ts";
import {gradientPathSteps} from "./gradient-path.ts";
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

function* indexedDirectrix(graph:IfcGeometryGraph,directrix:IfcEntity,maxPoints:number):IfcIoSteps<RingPoint[]> {
  exact(directrix,["IFCINDEXEDPOLYCURVE"]);
  const list=graph.ref(directrix.args[0]),segments=directrix.args[1]!,self=directrix.args[2]!;
  exact(list,["IFCCARTESIANPOINTLIST3D"]);
  if(self.kind!=="unset"&&(self.kind!=="enum"||self.value!=="F"))
    refuse("The indexed section directrix cannot self-intersect");
  const rows=ifcAggregate(list.args[0]);
  if(rows.length<2||rows.length>maxPoints)refuse("The indexed section directrix exceeds its point grant");
  const points:RingPoint[]=[];
  for(const entry of rows){
    yield;
    const coordinates=ifcAggregate(entry);
    if(coordinates.length!==3)refuse("The indexed section directrix requires three-dimensional coordinates");
    const point=coordinates.map(ifcNumber) as RingPoint;
    if(!point.every(Number.isFinite))refuse("The indexed section directrix requires finite coordinates");
    points.push(point);
  }
  if(segments.kind==="unset")return points;
  const path:RingPoint[]=[];
  let previous:number|undefined;
  for(const segment of ifcAggregate(segments)){
    yield;
    if(segment.kind!=="typedValue"||segment.value.name!=="IFCLINEINDEX"||segment.value.items.length!==1)
      return refuse("The indexed section directrix requires only straight line indices");
    const indices=ifcAggregate(segment.value.items[0]);
    if(indices.length<2||path.length+indices.length-(previous===undefined?0:1)>maxPoints)
      refuse("The indexed section directrix exceeds its line point grant");
    for(let i=0;i<indices.length;i++){
      yield;
      const value=indices[i]!;
      if(value.kind!=="integer"||value.value<1n||value.value>BigInt(points.length))
        return refuse("The indexed section directrix requires valid coordinate references");
      const at=Number(value.value)-1;
      if(i!==0||previous===undefined)path.push(points[at]!);
      else if(at!==previous)refuse("The indexed section directrix requires consecutive line indices");
      previous=at;
    }
  }
  return path;
}

function* directrixFrame(graph:IfcGeometryGraph,directrix:IfcEntity,maxPoints:number):IfcIoSteps<{
  from:RingPoint;dx:number;dy:number;length:number;
}> {
  let points:RingPoint[];
  if(directrix.name==="IFCPOLYLINE"){
    exact(directrix,["IFCPOLYLINE"]);
    const refs=ifcAggregate(directrix.args[0]);
    if(refs.length<2||refs.length>maxPoints)refuse("The section polyline requires a bounded point roster");
    points=[];
    for(const ref of refs){
      yield;
      const point=cartesian(graph,ref,3);
      if(!point.every(Number.isFinite))refuse("The section polyline requires finite coordinates");
      points.push(point);
    }
  }else if(directrix.name==="IFCINDEXEDPOLYCURVE")points=yield* indexedDirectrix(graph,directrix,maxPoints);
  else return refuse("The sectioned solid requires a straight horizontal polyline or indexed line directrix");

  const from=points[0],to=points.at(-1);
  if(!from||!to||from[2]!==to[2])return refuse("The section directrix requires distinct horizontal endpoints");
  const dx=to[0]-from[0],dy=to[1]-from[1],length=Math.hypot(dx,dy);
  if(!(length>0)||!Number.isFinite(length))refuse("The section directrix requires a finite positive length");
  const axis=Math.abs(dx)>=Math.abs(dy)?0:1,forward=to[axis]>from[axis];
  let previous=from[axis];
  for(let i=1;i<points.length-1;i++){
    yield;
    const point=points[i]!,at=point[axis];
    if(point[2]!==from[2]||(forward?at<=previous||at>=to[axis]:at>=previous||at<=to[axis])||
       !ifcPlanarCollinear(from,point,to))refuse("The section directrix must remain horizontal, collinear and ordered");
    previous=at;
  }
  return {from,dx,dy,length};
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
  if(point.args[3]?.kind!=="unset"||point.args.slice(1,3).some(v=>v.kind!=="unset"&&ifcNumber(v)!==0)||graph.ref(point.args[4]).id!==directrix.id)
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

function rectangle(graph:IfcGeometryGraph,profile:IfcEntity):RingPoint[] {
  if(profile.name!=="IFCRECTANGLEPROFILEDEF")return refuse("Varying sections require matching rectangular profiles");
  exact(profile,["IFCRECTANGLEPROFILEDEF"]);
  const kind=profile.args[0];
  if(kind?.kind!=="enum"||kind.value!=="AREA")refuse("A closed area section is required");
  const width=ifcNumber(profile.args[3])/2,height=ifcNumber(profile.args[4])/2;
  if(!(width>0&&height>0))refuse("A rectangular section requires positive finite dimensions");
  let x=0,y=0;
  if(profile.args[2]?.kind!=="unset"){
    const placement=graph.ref(profile.args[2]);
    exact(placement,["IFCAXIS2PLACEMENT2D"]);
    if(placement.args[1]?.kind!=="unset")refuse("Rectangular sections require the default profile direction");
    [x,y]=cartesian(graph,placement.args[0],2);
  }
  const left=x-width,right=x+width,base=y-height,top=y+height;
  if(!(left<right&&base<top)||![left,right,base,top].every(Number.isFinite))
    refuse("A rectangular section collapses at represented precision");
  return [[left,base,0],[right,base,0],[right,top,0],[left,top,0]];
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

function* gradientFrameSteps(graph:IfcGeometryGraph,item:IfcEntity,directrix:IfcEntity,representation:IfcEntity|undefined,world:IfcMatrix,scale:number,policy:IfcCurveSampling,limit:number) {
  if(!representation)return refuse("The gradient section requires a directly represented geometry context");
  const represented=graph.ref(representation.args[0]);
  const context=represented.name==="IFCGEOMETRICREPRESENTATIONSUBCONTEXT"?graph.ref(represented.args[6]):represented;
  exact(context,["IFCGEOMETRICREPRESENTATIONCONTEXT"]);
  const precision=ifcNumber(yield* field(graph,context,"IFCGEOMETRICREPRESENTATIONCONTEXT","Precision"));
  const profiles=ifcAggregate(item.args[1]),placements=ifcAggregate(item.args[2]);
  if(profiles.length!==2||placements.length!==2)return refuse("A gradient section requires two locations and one repeated closed profile");
  const profile=graph.ref(profiles[0]);
  if(profile.id!==graph.ref(profiles[1]).id||profile.name!=="IFCARBITRARYCLOSEDPROFILEDEF")
    refuse("A gradient section requires the same authored closed profile at both locations");
  const curve=graph.ref(profile.args[2]);
  if(curve.name==="IFCINDEXEDPOLYCURVE"&&curve.args[1]?.kind!=="unset"){
    for(const segment of ifcAggregate(curve.args[1])){
      yield;
      if(segment.kind!=="typedValue"||segment.value.name!=="IFCLINEINDEX")refuse("A gradient section requires a straight-edged profile");
    }
  }
  const points=yield* profilePoints(graph,profile,world,scale,policy,limit);
  let radius=0;
  for(const [x,y] of points){yield;radius=Math.max(radius,Math.hypot(x,y));}
  const worldNorm=Math.hypot(world[0],world[1],world[2],world[4],world[5],world[6],world[8],world[9],world[10]);
  const metres=worldNorm*scale;
  if(!(metres>0)||!Number.isFinite(metres))refuse("The gradient section requires a finite represented placement and scale");
  const tolerance=Math.max(policy.absoluteChordErrorMetres/metres,policy.relativeChordError*radius);
  if(!(tolerance>0)||!Number.isFinite(tolerance))refuse("The gradient section requires a positive finite sampling tolerance");
  const path=yield* gradientPathSteps(graph,directrix,Math.min(precision,tolerance),policy.maxSegments,radius);
  if(!Number.isFinite(radius)||radius*path.curvatureBound>0.25)
    refuse("The gradient section bend exceeds the represented profile envelope");
  return {path,points,tolerance,placements};
}

/** 🛣️ Reads the same certified distance domain used by the native gradient frame preview. */
export function* ifcGradientSectionRangeSteps(graph:IfcGeometryGraph,item:IfcEntity,directrix:IfcEntity,representation:IfcEntity,world:IfcMatrix,scale:number,policy:IfcCurveSampling,limit:number):IfcIoSteps<{length:number;curvature:number}> {
  const {path}=yield* gradientFrameSteps(graph,item,directrix,representation,world,scale,policy,limit);
  return {length:path.length,curvature:path.curvatureBound};
}

function* curvedSections(graph:IfcGeometryGraph,item:IfcEntity,directrix:IfcEntity,representation:IfcEntity|undefined,world:IfcMatrix,scale:number,policy:IfcCurveSampling,limit:number):IfcIoSteps<Pick<IfcTriangleMesh,"positions"|"indices">> {
  const {path,points,tolerance,placements}=yield* gradientFrameSteps(graph,item,directrix,representation,world,scale,policy,limit);
  const first=station(graph,placements[0]!,directrix),last=station(graph,placements[1]!,directrix),span=last-first;
  if(first<0||last>path.length||!(span>0))refuse("Gradient section stations must increase within the native curve length");
  const curvature=path.curvatureBound;
  if(span*curvature>Math.PI/3)refuse("The gradient section bend exceeds the represented profile envelope");
  const spacing=curvature===0?span:Math.min(Math.sqrt(4*tolerance/curvature),0.05/curvature);
  const sections:{depth:number;points:RingPoint[]}[]=[{depth:first,points}];
  let previous=first;
  for(const endpoint of [...path.knots,last]){
    yield;
    if(endpoint<=first||endpoint>last)continue;
    const count=Math.ceil((endpoint-previous)/spacing),remaining=sections.length-1+count;
    if(!Number.isSafeInteger(count)||count<=0||remaining>policy.maxSegments||3*points.length*(3*remaining+3)>limit)
      refuse("The gradient section samples exceed their original curve or mesh grant");
    for(let i=1;i<=count;i++){yield;sections.push({depth:i===count?endpoint:previous+i/count*(endpoint-previous),points});}
    previous=endpoint;
    if(endpoint===last)break;
  }
  return yield* sectionMesh(sections,limit,depth=>{
    const {origin,left,up}=path.at(depth);
    return ([x,y])=>ifcTransform(world,[origin[0]+left[0]*x+up[0]*y,origin[1]+left[1]*x+up[1]*y,origin[2]+left[2]*x+up[2]*y]).map(n=>n*scale) as RingPoint;
  });
}

/** 🏗️ Sweeps native constant or rectangular sections over their supported horizontal directrices. */
export function* ifcHorizontalSectionedSolidSteps(graph:IfcGeometryGraph,item:IfcEntity,world:IfcMatrix,scale:number,policy:IfcCurveSampling,limit:number,representation?:IfcEntity):IfcIoSteps<Pick<IfcTriangleMesh,"positions"|"indices">> {
  exact(item,["IFCSECTIONEDSOLIDHORIZONTAL"]);
  const directrix=graph.ref(item.args[0]);
  if(directrix.name==="IFCGRADIENTCURVE")return yield* curvedSections(graph,item,directrix,representation,world,scale,policy,limit);
  const {from,dx,dy,length}=yield* directrixFrame(graph,directrix,Math.min(policy.maxSegments+1,Math.floor(limit/3)));
  if(!(scale>0)||!Number.isFinite(scale))refuse("The sectioned solid requires finite positive length units");
  const profiles=ifcAggregate(item.args[1]),placements=ifcAggregate(item.args[2]);
  if(profiles.length<2||profiles.length!==placements.length||profiles.length>limit)
    refuse("The sectioned solid requires matching profile and station rosters");
  const profile=graph.ref(profiles[0]),rectangular=profile.name==="IFCRECTANGLEPROFILEDEF";
  if(rectangular&&(policy.maxSegments<4||36*profiles.length-12>limit))
    refuse("The rectangular section roster exceeds its point or mesh grant");
  const sections:{depth:number;points:RingPoint[]}[]=[];
  let first=0,last=-Infinity;
  for(let i=0;i<profiles.length;i++){
    yield;
    const at=station(graph,placements[i]!,directrix),section=graph.ref(profiles[i]);
    if(at<0||at>length||at<=last)refuse("Sections require increasing stations on their declared straight directrix");
    if(rectangular)sections.push({depth:at,points:rectangle(graph,section)});
    else if(section.id!==profile.id)refuse("Arbitrary sections require the same closed profile at every station");
    if(i===0)first=at;
    last=at;
  }
  const x=dx/length,y=dy/length;
  const local:IfcMatrix=[-y,x,0,0,0,0,1,0,x,y,0,0,from[0],from[1],from[2],1];
  const frame=ifcMultiply(world,local);
  if(!rectangular){
    const points=yield* profilePoints(graph,profile,frame,scale,policy,limit);
    sections.push({depth:first,points},{depth:last,points});
  }
  return yield* sectionMesh(sections,limit,depth=>point=>ifcTransform(frame,[point[0],point[1],depth]).map(n=>n*scale) as RingPoint);
}

function* sectionMesh(sections:{depth:number;points:RingPoint[]}[],limit:number,projectAt:(depth:number)=>(point:RingPoint)=>RingPoint):IfcIoSteps<Pick<IfcTriangleMesh,"positions"|"indices">> {
  const points=sections[0]!.points,ring=yield* counterclockwise(points),caps=yield* triangulateRingsSteps(points,[ring]),size=points.length;
  const final=(sections.length-1)*size;
  const writer=ifcArrayMeshWriterFactory(limit)(size*sections.length,caps.length*2+final*2);
  const vertices:RingPoint[]=[];
  try{
    for(const {depth,points} of sections){
      const project=projectAt(depth);
      for(const point of points){
        yield;
        const at=project(point);
        writer.point(vertices.length,...at);
        vertices.push(at);
      }
    }
    let index=0;
    const triangle=(a:number,b:number,c:number)=>{
      if(!triangleIsRepresentable(vertices[a]!,vertices[b]!,vertices[c]!))refuse("A section triangle collapses at represented precision");
      writer.triangle(index++,a,b,c);
    };
    for(const [a,b,c] of caps){yield;triangle(a,c,b);triangle(a+final,b+final,c+final);}
    for(let offset=0;offset<final;offset+=size)for(let i=0;i<ring.length;i++){
      yield;
      const a=offset+ring[i]!,b=offset+ring[(i+1)%ring.length]!;
      triangle(a,b,b+size);
      triangle(a,b+size,a+size);
    }
    return writer.finish();
  }finally{writer.close();}
}

/** 🧭 Sweeps a certified gradient using its authored vertical fixed-reference frame. */
export function* ifcFixedReferenceSteps(graph:IfcGeometryGraph,item:IfcEntity,world:IfcMatrix,scale:number,policy:IfcCurveSampling,limit:number,representation?:IfcEntity):IfcIoSteps<Pick<IfcTriangleMesh,"positions"|"indices">> {
  exact(item,["IFCFIXEDREFERENCESWEPTAREASOLID"]);
  if(!representation) return refuse("A fixed-reference sweep requires its directly represented precision");
  const represented=graph.ref(representation.args[0]);
  const context=represented.name==="IFCGEOMETRICREPRESENTATIONSUBCONTEXT"?graph.ref(represented.args[6]):represented;
  exact(context,["IFCGEOMETRICREPRESENTATIONCONTEXT"]);
  const precision=ifcNumber(yield* field(graph,context,"IFCGEOMETRICREPRESENTATIONCONTEXT","Precision"));
  const fixed=graph.ref(item.args[5]);exact(fixed,["IFCDIRECTION"]);
  const reference=ifcAggregate(fixed.args[0]);
  if(reference.length!==3||ifcNumber(reference[0])!==0||ifcNumber(reference[1])!==0||!(ifcNumber(reference[2])>0))return refuse("Fixed reference must be the positive vertical direction");
  const derived=graph.ref(item.args[0]);exact(derived,["IFCDERIVEDPROFILEDEF"]);
  if(derived.args[0]?.kind!=="enum"||derived.args[0].value!=="AREA")return refuse("A derived closed area profile is required");
  const op=graph.ref(derived.args[3]);exact(op,["IFCCARTESIANTRANSFORMATIONOPERATOR2D"]);
  const axis=graph.ref(op.args[0]);exact(axis,["IFCDIRECTION"]);
  const direction=ifcAggregate(axis.args[0]);
  const origin=cartesian(graph,op.args[2]!,2);
  if(direction.length!==2||ifcNumber(direction[0])!==0||!(ifcNumber(direction[1])<0)||op.args[1]?.kind!=="unset"||op.args[3]?.kind!=="unset"||origin[0]!==0||origin[1]!==0)return refuse("Unsupported derived profile transformation");
  const profile=graph.ref(derived.args[2]);exact(profile,["IFCARBITRARYCLOSEDPROFILEDEF"]);
  const curve=graph.ref(profile.args[2]);
  if(curve.name==="IFCINDEXEDPOLYCURVE"&&curve.args[1]?.kind!=="unset")for(const segment of ifcAggregate(curve.args[1])){yield;if(segment.kind!=="typedValue"||segment.value.name!=="IFCLINEINDEX")return refuse("Fixed-reference profiles require straight edges");}
  const points=yield* profilePoints(graph,profile,world,scale,policy,limit);
  const transformed:RingPoint[]=[];let radius=0;
  for(const [x,y] of points){yield;transformed.push([y,-x,0]);radius=Math.max(radius,Math.hypot(x,y));}
  const directrix=graph.ref(item.args[2]);exact(directrix,["IFCGRADIENTCURVE"]);
  const norm=Math.hypot(world[0],world[1],world[2],world[4],world[5],world[6],world[8],world[9],world[10]),metres=norm*scale;
  if(!(metres>0)||!Number.isFinite(metres))return refuse("A finite represented scale is required");
  const tolerance=Math.max(policy.absoluteChordErrorMetres/metres,policy.relativeChordError*radius);
  if(!(tolerance>0)||!Number.isFinite(tolerance))return refuse("A finite positive sampling tolerance is required");
  const path=yield* gradientPathSteps(graph,directrix,Math.min(precision,tolerance),policy.maxSegments,radius);
  if(!(path.minimumHorizontal>=0.5))return refuse("Fixed reference is insufficiently separated from a tangent");
  const measure=(value:IfcValue|undefined)=>{if(value?.kind!=="typedValue"||value.value.name!=="IFCLENGTHMEASURE"||value.value.items.length!==1)return refuse("Explicit length-valued sweep endpoints are required");return ifcNumber(value.value.items[0]);};
  const first=measure(item.args[3]),last=measure(item.args[4]),span=last-first;
  if(!Number.isFinite(first)||!Number.isFinite(last)||first<0||last>path.length||!(span>0))return refuse("Sweep endpoints must increase within the native gradient");
  const curvature=path.curvatureBound;
  if(!Number.isFinite(radius)||radius*curvature>0.25||span*curvature>Math.PI/3)return refuse("The gradient sweep exceeds its bounded envelope");
  const spacing=curvature===0?span:Math.min(Math.sqrt(4*tolerance/curvature),0.05/curvature);
  const sections:{depth:number;points:RingPoint[]}[]=[{depth:first,points:transformed}];let previous=first;
  for(const endpoint of [...path.knots,last]){
    yield;if(endpoint<=first||endpoint>last)continue;
    const count=Math.ceil((endpoint-previous)/spacing),remaining=sections.length-1+count;
    if(!Number.isSafeInteger(count)||count<=0||remaining>policy.maxSegments||3*points.length*(3*remaining+3)>limit)return refuse("The fixed-reference sweep exceeds its sampling grant");
    for(let i=1;i<=count;i++){yield;sections.push({depth:i===count?endpoint:previous+i/count*(endpoint-previous),points:transformed});}
    previous=endpoint;if(endpoint===last)break;
  }
  const frame=item.args[1]?.kind==="unset"?world:ifcMultiply(world,graph.axis(item.args[1]));
  try{return yield* sectionMesh(sections,limit,depth=>{
    const {origin,left,up}=path.at(depth);
    return ([x,y])=>ifcTransform(frame,[origin[0]+left[0]*(-y)+up[0]*x,origin[1]+left[1]*(-y)+up[1]*x,origin[2]+left[2]*(-y)+up[2]*x]).map(n=>n*scale) as RingPoint;
  });}catch(error){if(error instanceof Error&&error.message==="self-intersecting-polygon")return refuse("The fixed-reference profile must be simple");throw error;}
}
