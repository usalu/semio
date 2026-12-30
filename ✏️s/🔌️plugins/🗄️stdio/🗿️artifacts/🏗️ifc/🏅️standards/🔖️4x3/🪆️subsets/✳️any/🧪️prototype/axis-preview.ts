import {ifcStraightGridPolylineSteps} from "../🚪️io/geometry/grid-placement.ts";
import {IfcGeometryGraph,ifcAggregate,ifcMultiply,ifcTransform,ifcPlaneAngleScale} from "../🚪️io/geometry.ts";
import {captureIfcIoControlScope,ifcCheckpoint,runIfcIoSteps} from "../🚪️io/control.ts";
import {ifcNumber} from "../🚪️io/step.ts";
import type {IfcEntity,IfcValue} from "../🧬️schema/📸️snapshot/🟦️.ts";
import type {IfcMatrix,IfcCurveSampling} from "../🚪️io/geometry.ts";
import type {IfcIoControl} from "../🚪️io/control.ts";
import {captureIfcGeometryControl,ifcCircleSegments} from "../🚪️io/geometry/control.ts";
import {ifcGeometryVectorSteps} from "../🚪️io/geometry/vector.ts";
import {ifcIsSubtype} from "../🧬️schema/📚️catalog/🟦️.ts";
type Point=[number,number,number];
export type AxisLine={kind?:"grid";axisTag?:string;gridAxisId?:bigint;productId:bigint;representationId:bigint;itemId:bigint;points:[Point,Point]};

/** 📏 Extracts direct authored 3D axis lines without changing the triangle preview or its diagnostics. */
export async function inspectAxisLines(snapshot:any,source:any={}):Promise<{lines:AxisLine[];unsupported:bigint[]}>{
 const captured=captureIfcGeometryControl(source),scope=captureIfcIoControlScope(captured),control=scope.control;
 return scope.run(async()=>{
  const admitted=await IfcGeometryGraph.capture(snapshot,control);if(!admitted.artifact)throw Error("Axis graph unavailable");
  const graph=admitted.artifact,scale=await graph.lengthScaleAsync(control),lines:AxisLine[]=[],unsupported:bigint[]=[];
  if(!(scale>0)||!Number.isFinite(scale))throw Error("Invalid axis unit");
  for(const [i,p] of graph.snapshot.entities.entries()){
   if(i% (control.batchSize!) ===0)await ifcCheckpoint(control,"axis-products",i,graph.snapshot.entities.length);
   const representation=p.args[6];
   if(representation?.kind!=="reference")continue;
   const shape=graph.lookup(representation.value);
   if(shape?.name!=="IFCPRODUCTDEFINITIONSHAPE"||!ifcIsSubtype(p.name,"IFCPRODUCT"))continue;
   const reps=ifcAggregate(shape.args[2]);
   let footprint:IfcEntity|undefined,ambiguousFootprint=false;
   for(const [ri,rv] of reps.entries()){
    if(ri% (control.batchSize!) ===0)await ifcCheckpoint(control,"axis-representations",ri,reps.length);
    const rep=graph.ref(rv);if(rep.name!=="IFCSHAPEREPRESENTATION"||rep.args[1]?.kind!=="string"||rep.args[2]?.kind!=="string")continue;
    if(p.name==="IFCGRID"&&rep.args[1].value==="FootPrint"&&rep.args[2].value==="GeometricCurveSet"){
     if(footprint)ambiguousFootprint=true;else footprint=rep;
     continue;
    }
    if(rep.args[1].value!=="Axis"||rep.args[2].value!=="Curve3D")continue;
    const context=graph.ref(rep.args[0]),parent=context.name==="IFCGEOMETRICREPRESENTATIONSUBCONTEXT"?graph.ref(context.args[6]):context;
    if(parent.name!=="IFCGEOMETRICREPRESENTATIONCONTEXT")throw Error("Unsupported axis context");
    const world=await graph.placementAsync(p.args[5],control),frame=ifcMultiply(graph.axis(parent.args[4]),world),items=ifcAggregate(rep.args[3]);
    for(const [ii,iv] of items.entries()){
     if(ii% (control.batchSize!) ===0)await ifcCheckpoint(control,"axis-items",ii,items.length);
     const item=graph.ref(iv);
     if(item.name==="IFCTRIMMEDCURVE"){
      const arc=await circularAxis(graph,item,parent,frame,scale,captured.curveSampling,control,lines.length);
      if(!arc){unsupported.push(item.id);continue}
      for(const points of arc)lines.push({productId:p.id,representationId:rep.id,itemId:item.id,points});
      continue;
     }
     if(item.name!=="IFCPOLYLINE"||item.complex?.length||item.args.length!==1){unsupported.push(item.id);continue}
     const refs=ifcAggregate(item.args[0]);if(refs.length!==2){unsupported.push(item.id);continue}
     if((lines.length+1)*6>control.maxValues!)throw Error("Axis value grant exhausted");
     const points:Point[]=[];
     for(const v of refs){const local=await runIfcIoSteps(ifcGeometryVectorSteps(graph,v,"IFCCARTESIANPOINT",3),control,"axis-points");const point=ifcTransform(frame,local).map((n:number)=>n*scale) as Point;if(point.some(n=>!Number.isFinite(n)))throw Error("Nonfinite axis point");points.push(point)}
     if(points[0]!.every((n,i)=>n===points[1]![i]))throw Error("Collapsed axis line");
     lines.push({productId:p.id,representationId:rep.id,itemId:item.id,points:points as [Point,Point]});
    }
   }
   if(footprint){
    const gridLines=ambiguousFootprint?undefined:await gridAxisLines(graph,p,footprint,scale,control,lines.length);
    if(gridLines)for(const line of gridLines)lines.push(line);
    else unsupported.push(footprint.id);
   }
  }
  await ifcCheckpoint(control,"axis-complete",lines.length,lines.length);
  return {lines,unsupported};
 });
}

async function gridAxisLines(graph:IfcGeometryGraph,grid:IfcEntity,rep:IfcEntity,scale:number,control:IfcIoControl,previous:number):Promise<AxisLine[]|undefined>{
 const lookup=(value:IfcValue|undefined)=>value?.kind==="reference"?graph.lookup(value.value):undefined;
 const items=rep.args[3],u=grid.args[7],v=grid.args[8];
 if(grid.complex?.length||grid.args.length!==11||grid.args[9]?.kind!=="unset"||rep.complex?.length||rep.args.length!==4||
    items?.kind!=="aggregate"||items.value.length!==1||u?.kind!=="aggregate"||v?.kind!=="aggregate"||!u.value.length||!v.value.length)return;
 const set=lookup(items.value[0]),curves=set?.args[0],count=u.value.length+v.value.length;
 if(set?.name!=="IFCGEOMETRICCURVESET"||set.complex?.length||set.args.length!==1||curves?.kind!=="aggregate"||curves.value.length!==count)return;
 if((previous+count)*6>control.maxValues!)throw Error("Axis value grant exhausted");
 const context=lookup(rep.args[0]),parent=lookup(context?.args[6]),dimension=parent?.args[2],placement=lookup(grid.args[5]);
 if(context?.name!=="IFCGEOMETRICREPRESENTATIONSUBCONTEXT"||context.complex?.length||context.args.length!==10||
    context.args[0]?.kind!=="string"||context.args[0].value!=="FootPrint"||
    parent?.name!=="IFCGEOMETRICREPRESENTATIONCONTEXT"||parent.complex?.length||parent.args.length!==6||
    dimension?.kind!=="integer"||dimension.value!==3n||lookup(parent.args[4])?.name!=="IFCAXIS2PLACEMENT3D"||
    placement?.name!=="IFCLOCALPLACEMENT"||lookup(placement.args[1])?.name!=="IFCAXIS2PLACEMENT3D")return;
 if(!await graph.hasProjectContext(parent.id,control))return;
 const membership=new Map<bigint,{forward:boolean;axisTag?:string;gridAxisId:bigint}>();
 let index=0;
 for(const direction of [u.value,v.value])for(const value of direction){
  if(index++% (control.batchSize!) ===0)await ifcCheckpoint(control,"axis-grid-membership",index-1,count);
  const axis=lookup(value),curve=axis?.args[1],sense=axis?.args[2];
  if(axis?.name!=="IFCGRIDAXIS"||axis.complex?.length||axis.args.length!==3||curve?.kind!=="reference"||
     membership.has(curve.value)||sense?.kind!=="enum"||sense.value!=="T"&&sense.value!=="F")return;
  const owners=graph.gridOwnersFor(axis.id),owner=owners.next().value;
  if(owner?.grid.id!==grid.id||!owners.next().done)return;
  const tag=axis.args[0];
  const axisTag=tag?.kind==="string"&&tag.value.trim()&&!/\p{Cc}/u.test(tag.value)?tag.value:undefined;
  membership.set(curve.value,{forward:sense.value==="T",axisTag,gridAxisId:axis.id});
 }
 const frame=ifcMultiply(graph.axis(parent.args[4]),await graph.placementAsync(grid.args[5],control)),result:AxisLine[]=[];
 for(const [index,value] of curves.value.entries()){
  if(index% (control.batchSize!) ===0)await ifcCheckpoint(control,"axis-grid-curves",index,count);
  const curve=lookup(value);
  if(!curve)return;
  const member=membership.get(curve.id);if(!member)return;membership.delete(curve.id);
  const line=await runIfcIoSteps(ifcStraightGridPolylineSteps(graph,curve),control,"axis-grid-points");
  if(!line)return;
  const points=line.endpoints.map(([x,y])=>ifcTransform(frame,[x,y,0]).map(value=>value*scale) as Point);
  if(points.some(point=>point.some(value=>!Number.isFinite(value))))return;
  if(points[0]!.every((value,index)=>value===points[1]![index]))return;
  result.push({kind:"grid",axisTag:member.axisTag,gridAxisId:member.gridAxisId,productId:grid.id,representationId:rep.id,itemId:curve.id,points:member.forward?[points[0]!,points[1]!]:[points[1]!,points[0]!]});
 }
 return result;
}

async function circularAxis(graph:IfcGeometryGraph,item:IfcEntity,parent:IfcEntity,world:IfcMatrix,scale:number,policy:IfcCurveSampling,control:IfcIoControl,previous:number):Promise<[Point,Point][]|undefined>{
 const sense=item.args[3],master=item.args[4];
 if(item.complex?.length||item.args.length!==5||sense?.kind!=="enum"||sense.value!=="T"||master?.kind!=="enum"||!["PARAMETER","CARTESIAN"].includes(master.value))return;
 const circle=graph.ref(item.args[0]);if(circle.name!=="IFCCIRCLE"||circle.complex?.length||circle.args.length!==2||graph.ref(circle.args[0]).name!=="IFCAXIS2PLACEMENT3D")return;
 const radiusValue=circle.args[1],precisionValue=parent.args[3];
 if(!radiusValue||(radiusValue.kind!=="real"&&radiusValue.kind!=="integer")||!precisionValue||precisionValue.kind!=="real")return;
 const radius=ifcNumber(radiusValue),precision=ifcNumber(precisionValue);if(!(radius>0)||!Number.isFinite(radius*scale)||!(precision>0)||!Number.isFinite(precision)||precision>radius*.001)return;
 const angleScale=await ifcPlaneAngleScale(graph,control);if(!(angleScale>0)||!Number.isFinite(angleScale))return;
 const localFrame=graph.axis(circle.args[0]),absoluteFrame=ifcMultiply(world,localFrame),angles:number[]=[];
 for(const raw of [item.args[1],item.args[2]]){
  if(raw?.kind!=="aggregate"||raw.value.length!==2)return;
  const param=raw.value.find(x=>x.kind==="typedValue"&&x.value.name==="IFCPARAMETERVALUE"&&x.value.items.length===1),point=raw.value.find(x=>x.kind==="reference");
  if(!param||param.kind!=="typedValue"||!point||point.kind!=="reference")return;
  const scalar=param.value.items[0];if(!scalar||(scalar.kind!=="real"&&scalar.kind!=="integer"))return;
  const theta=ifcNumber(scalar)*angleScale;if(!Number.isFinite(theta)||theta<0||theta>2*Math.PI)return;
  const expected=ifcTransform(localFrame,[radius*Math.cos(theta),radius*Math.sin(theta),0]);
  const actual=await runIfcIoSteps(ifcGeometryVectorSteps(graph,point,"IFCCARTESIANPOINT",3),control,"axis-circle-trims");
  if(actual.some(n=>!Number.isFinite(n))||Math.hypot(...actual.map((n,i)=>n-expected[i]!))>precision)return;
  const offset=actual.map((n,i)=>n-localFrame[12+i]!);
  const u=offset.reduce((sum,n,i)=>sum+n*localFrame[i]!,0),v=offset.reduce((sum,n,i)=>sum+n*localFrame[4+i]!,0);
  const cartesian=Math.atan2(v,u),unwrapped=cartesian+2*Math.PI*Math.round((theta-cartesian)/(2*Math.PI));
  if(!Number.isFinite(unwrapped))return;
  angles.push(master.value==="CARTESIAN"?unwrapped:theta);
 }
 const span=angles[1]!-angles[0]!;if(!(span>0&&span<2*Math.PI))return;
 const metres=radius*scale,tolerance=Math.max(policy.absoluteChordErrorMetres,policy.relativeChordError*metres);
 const magnitude=Math.max(metres,1,...[world,localFrame,absoluteFrame].flatMap(m=>[12,13,14].map(i=>Math.abs(m[i]!*scale))));
 if(!Number.isFinite(magnitude)||!(metres>=2**-1022)||!Number.isFinite(tolerance)||magnitude*64*Number.EPSILON>tolerance/4)return;
 const stricter={...policy,absoluteChordErrorMetres:policy.absoluteChordErrorMetres/2,relativeChordError:policy.relativeChordError/2};
 const full=ifcCircleSegments(metres,stricter),count=Math.max(1,Math.ceil(full*span/(2*Math.PI)));
 if((previous+count)*6>control.maxValues!)throw Error("Axis value grant exhausted");
 const segments:[Point,Point][]=[],convert=(theta:number)=>ifcTransform(absoluteFrame,[radius*Math.cos(theta),radius*Math.sin(theta),0]).map(n=>n*scale) as Point;
 let start=convert(angles[0]!);if(start.some(n=>!Number.isFinite(n)))throw Error("Nonfinite axis point");
 for(let i=1;i<=count;i++){if(i%(control.batchSize!)===0)await ifcCheckpoint(control,"axis-circle",i,count);const end=convert(angles[0]!+span*i/count);if(end.some(n=>!Number.isFinite(n))||start.every((n,j)=>n===end[j]))throw Error("Collapsed axis arc");segments.push([start,end]);start=end}
 return segments;
}

