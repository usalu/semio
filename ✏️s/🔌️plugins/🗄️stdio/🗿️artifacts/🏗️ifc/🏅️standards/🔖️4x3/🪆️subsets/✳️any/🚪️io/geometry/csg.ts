/** 🧱️ Exact CSG primitive roots share current source owners and finite primitive geometry. */
import type {IfcEntity} from '../../🧬️schema/📸️snapshot/🟦️.ts';
import {IfcStepError,type IfcIoSteps} from '../control.ts';
import {ifcNumber} from '../step.ts';
import {ifcIdentity,ifcMultiply,ifcTransform,type IfcGeometryGraph,type IfcMatrix,type IfcTriangleMesh} from '../geometry.ts';
import {ifcMatrixOrientation} from '../orientation.ts';
import {blockPoint,BLOCK_TRIANGLES} from '../../../../../../📐️geometry/🧱️primitive/🟦️.ts';
import {ifcGeometryEntity as exact,ifcGeometryFieldSteps} from './source.ts';
import {ifcGeometryVectorSteps} from './vector.ts';
import {ifcSpatialCollinear} from './planar-collinearity.ts';
import {ifcAggregate,ifcNormalizeDirection} from '../geometry.ts';
import {ifcArrayMeshWriterFactory,type IfcMeshWriterFactory} from './mesh-writer.ts';
import {ifcCircularSolidWriteSteps,ifcHollowCircularSolidWriteSteps} from './circular-solid.ts';
import type {IfcCurveSampling} from './control.ts';

/** 📐️ Required primitive Position precedes represented frames; outward indices reach the central reflection owner. */
export function* ifcCsgSolidSteps(graph:IfcGeometryGraph,solid:IfcEntity,world:IfcMatrix,scale:number,policy:IfcCurveSampling,maxValues:number):IfcIoSteps<Pick<IfcTriangleMesh,'positions'|'indices'>>{
 yield;exact(solid,['IFCCSGSOLID']);const primitive=graph.ref(yield* ifcGeometryFieldSteps(graph,solid,'IFCCSGSOLID','TreeRootExpression'));
 return yield* ifcCsgPrimitiveSteps(graph,primitive,world,scale,policy,maxValues);
}
/** 🧱️ Borrow the actual declared primitive and current graph for both represented roots and Boolean operands. */
export function* ifcCsgPrimitiveSteps(graph:IfcGeometryGraph,primitive:IfcEntity,world:IfcMatrix,scale:number,policy:IfcCurveSampling,maxValues:number):IfcIoSteps<Pick<IfcTriangleMesh,'positions'|'indices'>>{
 return yield* ifcCsgPrimitiveWriteSteps(graph,primitive,world,scale,policy,ifcArrayMeshWriterFactory(maxValues));
}
/** 🧱️ Reserve the endpoint before any primitive coordinate or triangle backing is born. */
export function* ifcCsgPrimitiveWriteSteps<T>(graph:IfcGeometryGraph,primitive:IfcEntity,world:IfcMatrix,scale:number,policy:IfcCurveSampling,make:IfcMeshWriterFactory<T>):IfcIoSteps<T>{
 exact(primitive,['IFCBLOCK','IFCRIGHTCIRCULARCYLINDER','IFCRIGHTCIRCULARCONE']);const field=(entity:IfcEntity,owner:string,name:string)=>ifcGeometryFieldSteps(graph,entity,owner,name);
 const positionValue=yield* field(primitive,'IFCCSGPRIMITIVE3D','Position'),position=graph.ref(positionValue);exact(position,['IFCAXIS2PLACEMENT3D']);const location=graph.ref(yield* field(position,'IFCPLACEMENT','Location'));exact(location,['IFCCARTESIANPOINT']);for(const name of ['Axis','RefDirection']){yield;const value=yield* field(position,'IFCAXIS2PLACEMENT3D',name);if(value.kind!=='unset')exact(graph.ref(value),['IFCDIRECTION']);}
 const frame=ifcMultiply(world,graph.axis(positionValue));
 if(primitive.name!=='IFCBLOCK'){
  const height=ifcNumber(yield* field(primitive,primitive.name,'Height')),radius=ifcNumber(yield* field(primitive,primitive.name,primitive.name==='IFCRIGHTCIRCULARCONE'?'BottomRadius':'Radius'));
  if(!(scale>0)||!Number.isFinite(scale)||[height,radius].some(value=>!(value>0)||!Number.isFinite(value*scale))||!ifcMatrixOrientation(frame))throw new IfcStepError('geometry.csg','Positive finite circular primitive measures and nonsingular finite placement required');
  if(height*scale<2**-1022||radius*scale<2**-1022)throw new IfcStepError('geometry.precision','Circular primitive dimensions require normal binary64 SI measures');
  return yield* ifcCircularSolidWriteSteps({shape:primitive.name==='IFCRIGHTCIRCULARCONE'?'cone':'cylinder',radius,displacement:[0,0,height],profile:ifcIdentity(),frame,scale},policy,make);
 }
 const block=primitive,lengths:[number,number,number]=[ifcNumber(yield* field(block,'IFCBLOCK','XLength')),ifcNumber(yield* field(block,'IFCBLOCK','YLength')),ifcNumber(yield* field(block,'IFCBLOCK','ZLength'))];
 if(!(scale>0)||!Number.isFinite(scale)||lengths.some(n=>!(n>0)||!Number.isFinite(n*scale)||n*scale<2**-1022)||!ifcMatrixOrientation(frame))throw new IfcStepError('geometry.csg','Positive finite normal SI block lengths and nonsingular finite placement required');
 const writer=make(8,12),seen=new Set<string>();let failed=false;
 try{
 for(let at=0;at<8;at++){yield;const point=ifcTransform(frame,blockPoint(lengths,at));for(let axis=0;axis<3;axis++){point[axis]=point[axis]!*scale;if(!Number.isFinite(point[axis]))throw new IfcStepError('geometry.csg','Block coordinates exceed finite SI range');}const key=point.join(',');if(seen.has(key))throw new IfcStepError('geometry.csg','Block placement collapses distinct geometric corners');seen.add(key);writer.point(at,point[0],point[1],point[2]);}
 for(let at=0;at<BLOCK_TRIANGLES.length;at++){yield;const triangle=BLOCK_TRIANGLES[at]!;writer.triangle(at,triangle[0],triangle[1],triangle[2]);}yield;return writer.finish();
 }catch(error){failed=true;throw error;}finally{try{writer.close();}catch(error){if(!failed)throw error;}}
}

type DirectrixPoint=[number,number,number];

function refuseStraightDirectrix():never {
 throw new IfcStepError('geometry.swept-path','A connected monotonic straight 3D polyline or indexed line path is required');
}

function* ifcIndexedStraightPoints(graph:IfcGeometryGraph,curve:IfcEntity,accept:(point:DirectrixPoint)=>void):IfcIoSteps<void>{
 exact(curve,['IFCINDEXEDPOLYCURVE']);
 const pointList=graph.ref(yield* ifcGeometryFieldSteps(graph,curve,'IFCINDEXEDPOLYCURVE','Points'));
 exact(pointList,['IFCCARTESIANPOINTLIST3D']);
 const rows=ifcAggregate(yield* ifcGeometryFieldSteps(graph,pointList,'IFCCARTESIANPOINTLIST3D','CoordList'));
 const self=yield* ifcGeometryFieldSteps(graph,curve,'IFCINDEXEDPOLYCURVE','SelfIntersect');
 if(rows.length<2||self.kind!=='unset'&&(self.kind!=='enum'||self.value!=='F'))return refuseStraightDirectrix();
 const readPoint=(index:number):DirectrixPoint=>{
  const components=ifcAggregate(rows[index]);
  if(components.length!==3)return refuseStraightDirectrix();
  return [ifcNumber(components[0]),ifcNumber(components[1]),ifcNumber(components[2])];
 };
 const segments=yield* ifcGeometryFieldSteps(graph,curve,'IFCINDEXEDPOLYCURVE','Segments');
 if(segments.kind==='unset'){
  for(let index=0;index<rows.length;index++){yield;accept(readPoint(index));}
  return;
 }
 const list=ifcAggregate(segments);
 if(list.length===0)return refuseStraightDirectrix();
 const maximum=BigInt(rows.length);
 let previous:number|undefined;
 for(const item of list){
  yield;
  if(item.kind!=='typedValue'||item.value.name!=='IFCLINEINDEX'||item.value.items.length!==1)return refuseStraightDirectrix();
  const entries=ifcAggregate(item.value.items[0]);
  if(entries.length<2)return refuseStraightDirectrix();
  for(let index=0;index<entries.length;index++){
   yield;
   const value=entries[index]!;
   if(value.kind!=='integer'||value.value<1n||value.value>maximum)return refuseStraightDirectrix();
   const selected=Number(value.value)-1;
   if(index===0&&previous!==undefined){
    if(selected!==previous)return refuseStraightDirectrix();
    continue;
   }
   accept(readPoint(selected));
   previous=selected;
  }
 }
}

/** 🧵️ Bounded straight swept disks share the represented frame and one mesh grant. */
export function* ifcStraightSweptDiskSteps(graph:IfcGeometryGraph,solid:IfcEntity,world:IfcMatrix,scale:number,policy:IfcCurveSampling,maxValues:number):IfcIoSteps<Pick<IfcTriangleMesh,'positions'|'indices'>>{
 yield;exact(solid,['IFCSWEPTDISKSOLID']);const field=(name:string)=>ifcGeometryFieldSteps(graph,solid,'IFCSWEPTDISKSOLID',name);
 const path=graph.ref(yield* field('Directrix'));
 const directrix:{start?:DirectrixPoint;anchor?:DirectrixPoint;end?:DirectrixPoint;axis?:0|1|2;ascending?:boolean}={};
 const accept=(point:DirectrixPoint):void=>{
  if(!directrix.start){directrix.start=point;directrix.end=point;return;}
  if(!directrix.anchor){
   const start=directrix.start,axis=start[0]!==point[0]?0:start[1]!==point[1]?1:start[2]!==point[2]?2:undefined;
   if(axis===undefined)return refuseStraightDirectrix();
   directrix.anchor=point;
   directrix.axis=axis;
   directrix.ascending=point[axis]>start[axis];
  }else{
   const {start,anchor,end,axis,ascending}=directrix;
   if(axis===undefined||!end||(ascending?point[axis]<=end[axis]:point[axis]>=end[axis])||!ifcSpatialCollinear(start,point,anchor,axis))return refuseStraightDirectrix();
  }
  directrix.end=point;
 };
 if(path.name==='IFCPOLYLINE'){
  exact(path,['IFCPOLYLINE']);
  const points=ifcAggregate(yield* ifcGeometryFieldSteps(graph,path,'IFCPOLYLINE','Points'));
  for(const point of points)accept(yield* ifcGeometryVectorSteps(graph,point,'IFCCARTESIANPOINT',3));
 }else if(path.name==='IFCINDEXEDPOLYCURVE'){
  yield* ifcIndexedStraightPoints(graph,path,accept);
 }else return refuseStraightDirectrix();
 const {start,end,anchor}=directrix;
 if(!start||!end||!anchor)return refuseStraightDirectrix();
 const radius=ifcNumber(yield* field('Radius')),innerValue=yield* field('InnerRadius'),startParam=yield* field('StartParam'),endParam=yield* field('EndParam');
 if(startParam.kind!=='unset'||endParam.kind!=='unset')throw new IfcStepError('geometry.swept-parameters','Explicit swept disk parameters are not supported');
 const inner=innerValue.kind==='unset'?undefined:ifcNumber(innerValue),delta=end.map((n,i)=>n-start[i]!) as [number,number,number],length=Math.hypot(...delta);
 if(!(scale>0)||!Number.isFinite(scale)||!(radius>0)||!Number.isFinite(radius*scale)||radius*scale<2**-1022||!(length>0)||!Number.isFinite(length*scale)||length*scale<2**-1022||inner!==undefined&&(!(inner>0)||!(inner<radius)||!Number.isFinite(inner*scale)||inner*scale<2**-1022))throw new IfcStepError('geometry.swept-disk','Finite positive normal dimensions and a smaller positive bore are required');
 const z=ifcNormalizeDirection(delta),ref:[number,number,number]=Math.abs(z[2])<0.9?[0,0,1]:[0,1,0],cross=(a:readonly number[],b:readonly number[]):[number,number,number]=>[a[1]!*b[2]!-a[2]!*b[1]!,a[2]!*b[0]!-a[0]!*b[2]!,a[0]!*b[1]!-a[1]!*b[0]!],x=ifcNormalizeDirection(cross(ref,z)),y=cross(z,x);
 const local:IfcMatrix=[...x,0,...y,0,...z,0,...start,1],frame=ifcMultiply(world,local);
 if(!ifcMatrixOrientation(frame))throw new IfcStepError('geometry.placement','Finite nonsingular geometry frame required');
 if(inner===undefined)return yield* ifcCircularSolidWriteSteps({shape:'cylinder',radius,displacement:[0,0,length],profile:ifcIdentity(),frame,scale},policy,ifcArrayMeshWriterFactory(maxValues));
 return yield* ifcHollowCircularSolidWriteSteps({radius,inner,displacement:[0,0,length],profile:ifcIdentity(),frame,scale},policy,ifcArrayMeshWriterFactory(maxValues));
}
