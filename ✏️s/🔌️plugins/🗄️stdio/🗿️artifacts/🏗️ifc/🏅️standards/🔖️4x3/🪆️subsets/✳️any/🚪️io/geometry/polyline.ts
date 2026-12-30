/** 🪢️ Closed planar polyline area sweeps share checked ring topology and original continuations. */
import type {IfcEntity,IfcValue} from '../../🧬️schema/📸️snapshot/🟦️.ts';
import {ifcNumber} from '../step.ts';
import {IfcStepError,type IfcIoSteps} from '../control.ts';
import {ifcIdentity,ifcTransform,ifcMultiply,ifcAggregate,ifcNormalizeDirection,type IfcGeometryGraph,type IfcMatrix,type IfcTriangleMesh} from '../geometry.ts';
import {ifcIndexedProfileSteps} from "./indexed-profile.ts";
import {ifcGeometryEntity,ifcGeometryFieldSteps} from "./source.ts";
import {ifcCircleSegments,type IfcCurveSampling} from "./control.ts";
import {circleBasisRadius} from "../../../../../../📐️geometry/⭕️circle/🟦️.ts";
import {ifcArrayMeshWriterFactory,type IfcMeshWriterFactory} from "./mesh-writer.ts";
import {triangulateRingsSteps,type RingPoint} from '../../../../../../📐️geometry/🕳️rings/🟦️.ts';

/** 🕳️ Profile holes are explicit curve rings; relational openings remain a separate solid operation. */
export function* ifcPolylineExtrusionSteps(graph:IfcGeometryGraph,solid:IfcEntity,world:IfcMatrix,scale:number,policy:IfcCurveSampling,maxValues:number,composite?:{angleScale:number;precision:number;allowRecovery?:boolean;recovery?:{trim:bigint;segment:bigint}}):IfcIoSteps<Pick<IfcTriangleMesh,'positions'|'indices'>>{return yield* ifcPolylineExtrusionWriteSteps(graph,solid,world,scale,policy,maxValues,ifcArrayMeshWriterFactory(maxValues),composite);}
/** 🏗️ Stream checked ring caps and sides directly into a reserved owner. */
export function* ifcPolylineExtrusionWriteSteps<T>(graph:IfcGeometryGraph,solid:IfcEntity,world:IfcMatrix,scale:number,policy:IfcCurveSampling,maxValues:number,make:IfcMeshWriterFactory<T>,composite?:{angleScale:number;precision:number;allowRecovery?:boolean;recovery?:{trim:bigint;segment:bigint}}):IfcIoSteps<T>{
 yield;const profile=graph.ref(solid.args[0]),voids=profile.name==='IFCARBITRARYPROFILEDEFWITHVOIDS',hollow=profile.name==='IFCRECTANGLEHOLLOWPROFILEDEF',angle=profile.name==='IFCLSHAPEPROFILEDEF',channel=profile.name==='IFCUSHAPEPROFILEDEF',tee=profile.name==='IFCTSHAPEPROFILEDEF';
 if(solid.name!=='IFCEXTRUDEDAREASOLID'||solid.args.length!==4||solid.complex?.length||profile.complex?.length||profile.args[0]?.kind!=='enum'||profile.args[0].value!=='AREA'||(!hollow&&!angle&&!channel&&!tee&&((!voids&&profile.name!=='IFCARBITRARYCLOSEDPROFILEDEF')||profile.args.length!==(voids?4:3))))throw new IfcStepError('geometry.profile','Declared closed polyline or square-corner hollow rectangle AREA profile required');
 const inner=voids?ifcAggregate(profile.args[3]):[];if(voids&&!inner.length)throw new IfcStepError('geometry.profile','A voided profile requires inner curves');
 const position=solid.args[1];let solidFrame=ifcIdentity();if(position?.kind!=='unset'){if(graph.ref(position).name!=='IFCAXIS2PLACEMENT3D')throw new IfcStepError('geometry.placement','Solid placement must be three-dimensional');solidFrame=graph.axis(position);}
 const frame=ifcMultiply(world,solidFrame),points:RingPoint[]=[],rings:number[][]=[];
 if(hollow){
  ifcGeometryEntity(profile,['IFCRECTANGLEHOLLOWPROFILEDEF']);
  const field=(owner:string,name:string)=>ifcGeometryFieldSteps(graph,profile,owner,name);
  const position=yield* field('IFCPARAMETERIZEDPROFILEDEF','Position');let profileFrame=ifcIdentity();if(position.kind!=='unset'){if(graph.ref(position).name!=='IFCAXIS2PLACEMENT2D')throw new IfcStepError('geometry.placement','Profile placement must be two-dimensional');profileFrame=graph.axis(position);}
  const width=ifcNumber(yield* field('IFCRECTANGLEPROFILEDEF','XDim')),height=ifcNumber(yield* field('IFCRECTANGLEPROFILEDEF','YDim')),thickness=ifcNumber(yield* field('IFCRECTANGLEHOLLOWPROFILEDEF','WallThickness'));
  for(const name of ['InnerFilletRadius','OuterFilletRadius']){const value=yield* field('IFCRECTANGLEHOLLOWPROFILEDEF',name);if(value.kind!=='unset'&&ifcNumber(value)!==0)throw new IfcStepError('geometry.profile-fillet','Nonzero hollow rectangle fillets are not supported');}
  if(!(scale>0)||!Number.isFinite(scale)||![width,height,thickness].every(v=>v>0&&Number.isFinite(v*scale)&&v*scale>=2**-1022)||!(thickness<width/2)||!(thickness<height/2))throw new IfcStepError('geometry.profile','Positive finite normal dimensions and a nonempty bore are required');
  const x=width/2,y=height/2,ix=x-thickness,iy=y-thickness;if(!(ix>0)||!(iy>0)||ix===x||iy===y)throw new IfcStepError('geometry.precision','Hollow rectangle bore is not representable');
  const coordinates:[number,number][][]=[[[ -x,-y],[x,-y],[x,y],[-x,y]],[[-ix,-iy],[-ix,iy],[ix,iy],[ix,-iy]]];
  for(const ring of coordinates){const indices:number[]=[];for(const [x,y] of ring){yield;const point=ifcTransform(profileFrame,[x,y,0]);if(point.some(v=>!Number.isFinite(v)))throw new IfcStepError('geometry.range','Hollow rectangle profile coordinates exceed finite range');indices.push(points.length);points.push(point);}rings.push(indices);}
 }else if(angle){
  ifcGeometryEntity(profile,['IFCLSHAPEPROFILEDEF']);
  const field=(owner:string,name:string)=>ifcGeometryFieldSteps(graph,profile,owner,name),position=yield* field('IFCPARAMETERIZEDPROFILEDEF','Position');let profileFrame=ifcIdentity();if(position.kind!=='unset'){if(graph.ref(position).name!=='IFCAXIS2PLACEMENT2D')throw new IfcStepError('geometry.placement','Profile placement must be two-dimensional');profileFrame=graph.axis(position);}
  const depth=ifcNumber(yield* field('IFCLSHAPEPROFILEDEF','Depth')),widthValue=yield* field('IFCLSHAPEPROFILEDEF','Width'),width=widthValue.kind==='unset'?depth:ifcNumber(widthValue),thickness=ifcNumber(yield* field('IFCLSHAPEPROFILEDEF','Thickness'));
  for(const name of ['FilletRadius','EdgeRadius','LegSlope']){const value=yield* field('IFCLSHAPEPROFILEDEF',name);if(value.kind!=='unset'&&ifcNumber(value)!==0)throw new IfcStepError('geometry.profile-fillet','Nonzero L-profile fillets or leg slope are not supported');}
  if(!(scale>0)||!Number.isFinite(scale)||![width,depth,thickness].every(v=>v>0&&Number.isFinite(v*scale)&&v*scale>=2**-1022)||!(thickness<width)||!(thickness<depth))throw new IfcStepError('geometry.profile','Positive finite normal dimensions and thinner legs are required');
  const x=width/2,y=depth/2,ix=-x+thickness,iy=-y+thickness;if(!(ix>-x&&ix<x&&iy>-y&&iy<y))throw new IfcStepError('geometry.precision','L-profile legs are not representable');
  const ring:number[]=[];for(const [px,py] of [[-x,-y],[x,-y],[x,iy],[ix,iy],[ix,y],[-x,y]]){yield;const point=ifcTransform(profileFrame,[px!,py!,0]);if(point.some(v=>!Number.isFinite(v)))throw new IfcStepError('geometry.range','L-profile coordinates exceed finite range');ring.push(points.length);points.push(point);}rings.push(ring);
 }else if(channel||tee){
  const profileName=channel?'IFCUSHAPEPROFILEDEF':'IFCTSHAPEPROFILEDEF';
  ifcGeometryEntity(profile,[profileName]);
  const field=(owner:string,name:string)=>ifcGeometryFieldSteps(graph,profile,owner,name);
  const position=yield* field('IFCPARAMETERIZEDPROFILEDEF','Position');let profileFrame=ifcIdentity();
  if(position.kind!=='unset'){if(graph.ref(position).name!=='IFCAXIS2PLACEMENT2D')throw new IfcStepError('geometry.placement','Profile placement must be two-dimensional');profileFrame=graph.axis(position);}
  const depth=ifcNumber(yield* field(profileName,'Depth')),width=ifcNumber(yield* field(profileName,'FlangeWidth')),web=ifcNumber(yield* field(profileName,'WebThickness')),flange=ifcNumber(yield* field(profileName,'FlangeThickness'));
  const radiusValue=tee?yield* field(profileName,'FilletRadius'):undefined;const radius=radiusValue&&radiusValue.kind!=='unset'?ifcNumber(radiusValue):0;
  const unsupported=channel?['FilletRadius','EdgeRadius','FlangeSlope']:['FlangeEdgeRadius','WebEdgeRadius','WebSlope','FlangeSlope'];
  for(const name of unsupported){const value=yield* field(profileName,name);if(value.kind!=='unset'&&ifcNumber(value)!==0)throw new IfcStepError('geometry.profile-fillet','Nonzero fillets or slopes are not supported for this profile');}
  const flangeLimit=channel?depth/2:depth;
  if(!(scale>0)||!Number.isFinite(scale)||![width,depth,web,flange].every(v=>v>0&&Number.isFinite(v*scale)&&v*scale>=2**-1022)||!(web<width)||!(flange<flangeLimit))throw new IfcStepError('geometry.profile','Positive finite normal dimensions and thinner section walls are required');
  const x=width/2,y=depth/2,ix=channel?-x+web:web/2,iy=y-flange;
  if(!(ix>(channel?-x:0)&&ix<x&&iy>(channel?0:-y)&&iy<y))throw new IfcStepError('geometry.precision','Profile walls are not representable');
  if(!Number.isFinite(radius)||radius<0)throw new IfcStepError('geometry.profile-fillet','A finite nonnegative fillet radius is required');
  const outline=channel
   ? [[-x,-y],[x,-y],[x,-iy],[ix,-iy],[ix,iy],[x,iy],[x,y],[-x,y]]
   : [[-ix,-y],[ix,-y],[ix,iy],[x,iy],[x,y],[-x,y],[-x,iy],[-ix,iy]];
  const ring:number[]=[];
  const append=(px:number,py:number)=>{const point=ifcTransform(profileFrame,[px,py,0]);if(point.some(v=>!Number.isFinite(v)))throw new IfcStepError('geometry.range','Profile coordinates exceed finite range');ring.push(points.length);points.push(point);};
  if(tee&&radius>0){
   if(!Number.isFinite(radius*scale)||radius*scale<2**-1022||!(ix+radius>ix&&ix+radius<x&&iy-radius<iy&&iy-radius>-y))throw new IfcStepError('geometry.profile-fillet','Fillet tangents require finite normal radius and separate straight edges');
   const combined=ifcMultiply(frame,profileFrame),worldRadius=circleBasisRadius(radius*scale,[combined[0],combined[1],combined[2]],[combined[4],combined[5],combined[6]]);
   if(worldRadius===undefined)throw new IfcStepError('geometry.precision','Fillet basis is not representable');
   const quarter=ifcCircleSegments(worldRadius,policy)/4,count=2*quarter+8;
   if(!Number.isSafeInteger(count)||count>policy.maxSegments||!Number.isSafeInteger(18*count-12)||18*count-12>maxValues)throw new IfcStepError('geometry.limit','Fillet exceeds original curve or mesh grant');
   yield;append(-ix,-y);yield;append(ix,-y);
   for(let i=0;i<=quarter;i++){yield;const t=Math.PI-Math.PI*i/(2*quarter);append(i===0?ix:i===quarter?ix+radius:ix+radius+radius*Math.cos(t),i===0?iy-radius:i===quarter?iy:iy-radius+radius*Math.sin(t));}
   for(const [px,py] of [[x,iy],[x,y],[-x,y],[-x,iy]]){yield;append(px!,py!);}
   for(let i=0;i<=quarter;i++){yield;const t=Math.PI/2-Math.PI*i/(2*quarter);append(i===0?-ix-radius:i===quarter?-ix:-ix-radius+radius*Math.cos(t),i===0?iy:i===quarter?iy-radius:iy-radius+radius*Math.sin(t));}
  }else for(const [px,py] of outline){yield;append(px!,py!);}
  rings.push(ring);
 }else for(let ordinal=0;ordinal<=inner.length;ordinal++){
  yield;const curve=graph.ref(ordinal?inner[ordinal-1]:profile.args[2]),ring:number[]=[];
  if(curve.name==='IFCCOMPOSITECURVE'){
   if(ordinal||!composite)throw new IfcStepError('geometry.profile-curve','Direct composite outer curve with declared units and context precision required');
   ifcGeometryEntity(profile,['IFCARBITRARYCLOSEDPROFILEDEF']);
   const outer=yield* ifcGeometryFieldSteps(graph,profile,'IFCARBITRARYCLOSEDPROFILEDEF','OuterCurve');
   if(graph.ref(outer).id!==curve.id)throw new IfcStepError('geometry.profile-curve','Declared outer curve required');
   const boundary=yield* compositeCircleSegmentSteps(graph,curve,frame,scale,policy,maxValues,composite);
   for(const point of boundary){yield;ring.push(points.length);points.push(point);}
  }else if(curve.name==='IFCINDEXEDPOLYCURVE'){const boundary=yield* ifcIndexedProfileSteps(graph,curve,frame,scale,policy,maxValues);if(18*(points.length+boundary.length)>maxValues)throw new IfcStepError('geometry.limit','Indexed profile rings exceed the original grant');for(const point of boundary){yield;ring.push(points.length);points.push(point);}}else{if(curve.name!=='IFCPOLYLINE'||curve.args.length!==1||curve.complex?.length)throw new IfcStepError('geometry.profile-curve','An explicit closed two-dimensional polyline is required');const references=ifcAggregate(curve.args[0]);if(references.length<4)throw new IfcStepError('geometry.profile-curve','A closed profile requires at least three distinct vertices');for(const value of references){yield;const point=graph.ref(value),coordinates=ifcAggregate(point.args[0]);if(point.name!=='IFCCARTESIANPOINT'||point.args.length!==1||point.complex?.length||coordinates.length!==2)throw new IfcStepError('geometry.profile-dimension','Profile polyline points must have exactly two coordinates');ring.push(points.length);points.push([ifcNumber(coordinates[0]),ifcNumber(coordinates[1]),0]);}const first=points[ring[0]!]!,last=points[ring[ring.length-1]!]!;if(first[0]!==last[0]||first[1]!==last[1])throw new IfcStepError('geometry.profile-closure','Profile polyline must be explicitly closed');points.pop();ring.pop();}
  const first=points[ring[0]!]!;
  let extent=0;for(const id of ring){yield;const point=points[id]!;extent=Math.max(extent,Math.abs(point[0]-first[0]),Math.abs(point[1]-first[1]));}
  if(!Number.isFinite(extent)||extent<=0)throw new IfcStepError('geometry.profile-range','A finite nondegenerate profile is required');
  let area=0;for(let at=0;at<ring.length;at++){yield;const a=points[ring[at]!]!,b=points[ring[(at+1)%ring.length]!]!;area+=(a[0]-first[0])/extent*((b[1]-first[1])/extent)-(b[0]-first[0])/extent*((a[1]-first[1])/extent);}
  if(!Number.isFinite(area)||area===0)throw new IfcStepError('geometry.profile-area','A nonzero finite profile area is required');
  if((area>0)!==(ordinal===0))for(let at=0;at<Math.floor(ring.length/2);at++){yield;const other=ring.length-at-1,value=ring[at]!;ring[at]=ring[other]!;ring[other]=value;}
  rings.push(ring);
 }
 const direction=graph.ref(solid.args[2]);if(direction.name!=='IFCDIRECTION'||direction.args.length!==1||ifcAggregate(direction.args[0]).length!==3)throw new IfcStepError('geometry.direction','An explicit three-dimensional extrusion direction is required');
 const vector=ifcNormalizeDirection(graph.vector(solid.args[2])),depth=ifcNumber(solid.args[3]);if(depth<=0||vector[2]===0||!Number.isFinite(scale)||scale<=0)throw new IfcStepError('geometry.extrusion','Positive depth, transverse direction and finite SI scale required');
 if((angle||channel||tee||composite)&&(!Number.isFinite(depth*scale)||depth*scale<2**-1022||Math.abs(depth*vector[2]*scale)<2**-1022))throw new IfcStepError('geometry.precision','Profile depth and transverse height require normal binary64 SI measures');
 if(!Number.isSafeInteger(18*points.length+12*(rings.length-1)-12)||18*points.length+12*(rings.length-1)-12>maxValues)throw new IfcStepError('geometry.limit','Profile output exceeds the original mesh grant');
 const caps=yield* triangulateRingsSteps(points,rings),count=points.length,writer=make(2*count,2*caps.length+2*count);let failed=false;
 try{for(let layer=0;layer<2;layer++)for(let index=0;index<count;index++){yield;const source=points[index]!,local=source.map((n,k)=>n+layer*depth*vector[k]!) as RingPoint,point=ifcTransform(frame,local).map(n=>n*scale) as RingPoint;if(point.some(n=>!Number.isFinite(n)))throw new IfcStepError('geometry.range','Sweep coordinates exceed finite SI range');writer.point(layer*count+index,...point);}
 const pointAt=(index:number):RingPoint=>{const layer=index>=count?1:0,source=points[index%count]!,local=source.map((n,k)=>n+layer*depth*vector[k]!) as RingPoint;return ifcTransform(frame,local).map(n=>n*scale) as RingPoint;};
 const checked=(a:number,b:number,c:number)=>{if(hollow||angle||channel||tee||composite){const p=pointAt(a),q=pointAt(b),r=pointAt(c),u=q.map((v,k)=>v-p[k]!),v=r.map((v,k)=>v-p[k]!),us=Math.max(...u.map(Math.abs)),vs=Math.max(...v.map(Math.abs));if(!Number.isFinite(us)||!Number.isFinite(vs)||us===0||vs===0)throw new IfcStepError('geometry.precision','Profile vertices collapse at represented precision');const x=u.map(n=>n/us),y=v.map(n=>n/vs);if(x[1]!*y[2]!-x[2]!*y[1]===0&&x[2]!*y[0]!-x[0]!*y[2]===0&&x[0]!*y[1]!-x[1]!*y[0]===0)throw new IfcStepError('geometry.precision','Profile triangles collapse at represented precision');}writer.triangle(triangle++,a,b,c);};
 const positive=vector[2]>0;let triangle=0;for(const[a,b,c]of caps){yield;checked(a,positive?c:b,positive?b:c);checked(a+count,(positive?b:c)+count,(positive?c:b)+count);}
 for(const ring of rings)for(let at=0;at<ring.length;at++){yield;const a=ring[at]!,b=ring[(at+1)%ring.length]!,faces=positive?[[a,b,b+count],[a,b+count,a+count]]:[[b,a,a+count],[b,a+count,b+count]];for(const face of faces)checked(face[0]!,face[1]!,face[2]!);}
 return writer.finish();}catch(error){failed=true;throw error;}finally{try{writer.close();}catch(error){if(!failed)throw error;}}
}

/** 🌓 Evaluate a proven circle-and-chord boundary using declared parameter and context precision. */
function* compositeCircleSegmentSteps(graph:IfcGeometryGraph,curve:IfcEntity,frame:IfcMatrix,scale:number,policy:IfcCurveSampling,maxValues:number,context:{angleScale:number;precision:number;allowRecovery?:boolean;recovery?:{trim:bigint;segment:bigint}}):IfcIoSteps<RingPoint[]>{
 const fail=():never=>{throw new IfcStepError('geometry.profile-curve','A continuous parameter-trimmed line and circle with consistent senses and bounded endpoints are required');};
 const field=(entity:IfcEntity,owner:string,name:string)=>ifcGeometryFieldSteps(graph,entity,owner,name);
 const parameter=(value:IfcValue):number=>{
  const entries=ifcAggregate(value),entry=entries[0];
  if(entries.length!==1||entry?.kind!=='typedValue'||entry.value.name!=='IFCPARAMETERVALUE'||entry.value.items.length!==1)return fail();
  return ifcNumber(entry.value.items[0]);
 };
 ifcGeometryEntity(curve,['IFCCOMPOSITECURVE']);
 const segments=ifcAggregate(yield* field(curve,'IFCCOMPOSITECURVE','Segments'));
 const self=yield* field(curve,'IFCCOMPOSITECURVE','SelfIntersect');
 if((segments.length!==2&&segments.length!==3)||self.kind!=='unset'&&(self.kind!=='enum'||!['F','U'].includes(self.value)))return fail();
 const trim:{basis:IfcEntity;a:number;b:number;same:"T"|"F";sense:"T"|"F";trimId:bigint;segmentId:bigint}[]=[];
 for(const ref of segments){
  yield;
  const segment=graph.ref(ref);
  ifcGeometryEntity(segment,['IFCCOMPOSITECURVESEGMENT']);
  const transition=yield* field(segment,'IFCSEGMENT','Transition');
  const same=yield* field(segment,'IFCCOMPOSITECURVESEGMENT','SameSense');
  if(transition.kind!=='enum'||transition.value!=='CONTINUOUS'||same.kind!=='enum'||!['T','F'].includes(same.value))return fail();
  const curve=graph.ref(yield* field(segment,'IFCCOMPOSITECURVESEGMENT','ParentCurve'));
  ifcGeometryEntity(curve,['IFCTRIMMEDCURVE']);
  const sense=yield* field(curve,'IFCTRIMMEDCURVE','SenseAgreement');
  const preference=yield* field(curve,'IFCTRIMMEDCURVE','MasterRepresentation');
  if(sense.kind!=='enum'||!['T','F'].includes(sense.value)||preference.kind!=='enum'||preference.value!=='PARAMETER')return fail();
  const a=parameter(yield* field(curve,'IFCTRIMMEDCURVE','Trim1'));
  const b=parameter(yield* field(curve,'IFCTRIMMEDCURVE','Trim2'));
  if(!Number.isFinite(a)||!Number.isFinite(b))return fail();
  trim.push({basis:graph.ref(yield* field(curve,'IFCTRIMMEDCURVE','BasisCurve')),a,b,same:same.value as 'T'|'F',sense:sense.value as 'T'|'F',trimId:curve.id,segmentId:segment.id});
 }
 if(trim.length===3&&trim[0]!.basis.name==='IFCELLIPSE'){
  const recovered=context.allowRecovery===true&&trim[0]!.sense==='T'&&trim[0]!.same==='T'&&trim[1]!.sense==='F'&&trim[1]!.same==='T'&&trim[2]!.sense==='T'&&trim[2]!.same==='T';
  if(!recovered&&trim.some(part=>part.sense!=='T'))return fail();
  const result=yield* compositeEllipseSectorSteps(graph,trim,frame,scale,policy,maxValues,context,recovered);
  if(recovered)context.recovery={trim:trim[1]!.trimId,segment:trim[1]!.segmentId};
  return result;
 }
 if(trim.some(part=>part.same!=='T'||part.sense!=='T'))return fail();
 if(trim.length===3)return yield* compositeThreeArcSteps(graph,trim,frame,scale,policy,maxValues,context);
 const [line,arc]=trim;
 if(!line||!arc)return fail();
 ifcGeometryEntity(line.basis,['IFCLINE']);
 ifcGeometryEntity(arc.basis,['IFCCIRCLE']);
 if(!(line.b>line.a)||!(context.angleScale>0)||!Number.isFinite(context.angleScale)||!(context.precision>0)||!Number.isFinite(context.precision))return fail();
 const origin=graph.ref(yield* field(line.basis,'IFCLINE','Pnt'));
 ifcGeometryEntity(origin,['IFCCARTESIANPOINT']);
 const xy=ifcAggregate(yield* field(origin,'IFCCARTESIANPOINT','Coordinates'));
 if(xy.length!==2)return fail();
 const vector=graph.ref(yield* field(line.basis,'IFCLINE','Dir'));
 ifcGeometryEntity(vector,['IFCVECTOR']);
 const orientation=yield* field(vector,'IFCVECTOR','Orientation');
 const direction=graph.ref(orientation);
 ifcGeometryEntity(direction,['IFCDIRECTION']);
 if(ifcAggregate(yield* field(direction,'IFCDIRECTION','DirectionRatios')).length!==2)return fail();
 const normalized=ifcNormalizeDirection(graph.vector(orientation));
 const magnitude=ifcNumber(yield* field(vector,'IFCVECTOR','Magnitude'));
 if(!(magnitude>0)||!Number.isFinite(magnitude))return fail();
 const lineAt=(t:number):RingPoint=>[ifcNumber(xy[0])+t*magnitude*normalized[0],ifcNumber(xy[1])+t*magnitude*normalized[1],0];
 const position=yield* field(arc.basis,'IFCCONIC','Position');
 if(graph.ref(position).name!=='IFCAXIS2PLACEMENT2D')return fail();
 const basis=graph.axis(position);
 const radius=ifcNumber(yield* field(arc.basis,'IFCCIRCLE','Radius'));
 if(!(radius>0)||!Number.isFinite(radius*scale)||radius*scale<2**-1022)return fail();
 const tau=2*Math.PI,start=arc.a*context.angleScale,end=arc.b*context.angleScale;
 const delta=((end-start)%tau+tau)%tau;
 if(!Number.isFinite(start)||!Number.isFinite(end)||Math.abs(start)>tau||Math.abs(end)>tau||!(delta>0&&delta<tau))return fail();
 const at=(t:number):RingPoint=>ifcTransform(basis,[radius*Math.cos(t),radius*Math.sin(t),0]);
 const a=at(start),b=at(start+delta),l0=lineAt(line.a),l1=lineAt(line.b);
 if([...a,...b,...l0,...l1].some(v=>!Number.isFinite(v)))return fail();
 const combined=ifcMultiply(frame,basis);
 const worldRadius=circleBasisRadius(radius*scale,[combined[0],combined[1],combined[2]],[combined[4],combined[5],combined[6]]);
 if(worldRadius===undefined)return fail();
 const worldTolerance=Math.max(policy.absoluteChordErrorMetres,policy.relativeChordError*worldRadius);
 const joins=(p:RingPoint,q:RingPoint)=>{
  const dx=p[0]-q[0],dy=p[1]-q[1];
  const distance=Math.hypot(dx,dy);
  const worldDistance=Math.hypot(frame[0]*dx+frame[4]*dy,frame[1]*dx+frame[5]*dy,frame[2]*dx+frame[6]*dy)*scale;
  return Number.isFinite(distance)&&Number.isFinite(worldDistance)&&distance<=context.precision&&worldDistance<=worldTolerance;
 };
 if(!joins(a,l1)||!joins(b,l0))return fail();
 const count=ifcCircleSegments(worldRadius,policy),steps=Math.ceil(delta*count/tau);
 if(!Number.isSafeInteger(steps)||steps<2||steps+1>policy.maxSegments||18*(steps+1)>maxValues)throw new IfcStepError('geometry.limit','Composite profile exceeds original curve or mesh grant');
 const result:RingPoint[]=[];
 for(let i=0;i<=steps;i++){
  yield;
  const point=i===0?a:i===steps?b:at(start+delta*i/steps);
  if(point.some(n=>!Number.isFinite(n)))return fail();
  result.push(point);
 }
 return result;
}

/** 🔺 Evaluate only bounded, simple, convex three-circle composite profiles. */
function* compositeThreeArcSteps(graph:IfcGeometryGraph,trim:{basis:IfcEntity;a:number;b:number}[],frame:IfcMatrix,scale:number,policy:IfcCurveSampling,maxValues:number,context:{angleScale:number;precision:number;allowRecovery?:boolean;recovery?:{trim:bigint;segment:bigint}}):IfcIoSteps<RingPoint[]>{
 const fail=():never=>{throw new IfcStepError('geometry.profile-curve','Three bounded, disjoint minor circular arcs with a simple convex closure are required');};
 if(!(context.angleScale>0)||!Number.isFinite(context.angleScale)||!(context.precision>0)||!Number.isFinite(context.precision))return fail();
 const tau=2*Math.PI,arcs:{center:RingPoint;radius:number;start:number;span:number;worldRadius:number;at:(angle:number)=>RingPoint;steps:number}[]=[];
 for(const entry of trim){
  yield;
  ifcGeometryEntity(entry.basis,['IFCCIRCLE']);
  const position=yield* ifcGeometryFieldSteps(graph,entry.basis,'IFCCONIC','Position');
  if(graph.ref(position).name!=='IFCAXIS2PLACEMENT2D')return fail();
  const basis=graph.axis(position),radius=ifcNumber(yield* ifcGeometryFieldSteps(graph,entry.basis,'IFCCIRCLE','Radius'));
  if(!(radius>0)||!Number.isFinite(radius*scale)||radius*scale<2**-1022)return fail();
  const localStart=entry.a*context.angleScale,localEnd=entry.b*context.angleScale,span=((localEnd-localStart)%tau+tau)%tau;
  if(!Number.isFinite(localStart)||!Number.isFinite(localEnd)||Math.abs(localStart)>tau||Math.abs(localEnd)>tau||!(span>0&&span<=Math.PI/2))return fail();
  const combined=ifcMultiply(frame,basis),worldRadius=circleBasisRadius(radius*scale,[combined[0],combined[1],combined[2]],[combined[4],combined[5],combined[6]]);
  if(worldRadius===undefined)return fail();
  const count=ifcCircleSegments(worldRadius,policy),steps=Math.ceil(span*count/tau);
  if(!Number.isSafeInteger(steps)||steps<2)throw new IfcStepError('geometry.limit','Three-arc sampling requires at least two chords per segment');
  arcs.push({center:[basis[12],basis[13],0],radius,start:Math.atan2(basis[1],basis[0])+localStart,span,worldRadius,at:(angle:number)=>ifcTransform(basis,[radius*Math.cos(angle),radius*Math.sin(angle),0]),steps});
 }
 const commonRadius=arcs[0]!.radius;
 if(arcs.some(arc=>arc.radius!==commonRadius||Math.abs(arc.span-Math.PI/3)>128*Number.EPSILON))return fail();
 const near=(a:RingPoint,b:RingPoint,limit:number)=>{
  const x=a[0]-b[0],y=a[1]-b[1],distance=Math.hypot(x,y);
  const world=Math.hypot(frame[0]*x+frame[4]*y,frame[1]*x+frame[5]*y,frame[2]*x+frame[6]*y)*scale;
  return Number.isFinite(distance)&&Number.isFinite(world)&&distance<=context.precision&&world<=limit;
 };
 for(let i=0;i<3;i++){
  const a=arcs[i]!,b=arcs[(i+1)%3]!,aLocal=trim[i]!.a*context.angleScale,bLocal=trim[(i+1)%3]!.a*context.angleScale;
  const limit=Math.max(policy.absoluteChordErrorMetres,policy.relativeChordError*Math.min(a.worldRadius,b.worldRadius));
  if(!near(a.at(aLocal+a.span),b.at(bLocal),limit))return fail();
 }
 const within=(a:typeof arcs[number],x:number,y:number)=>{
  const t=((Math.atan2(y,x)-a.start)%tau+tau)%tau;
  return t<=a.span+1e-10||t>=tau-1e-10;
 };
 for(let i=0;i<3;i++)for(let j=i+1;j<3;j++){
  yield;
  const a=arcs[i]!,b=arcs[j]!,dx=b.center[0]-a.center[0],dy=b.center[1]-a.center[1],d=Math.hypot(dx,dy),extent=Math.max(d,a.radius,b.radius);
  if(!(d>0)||!Number.isFinite(extent))return fail();
  if(Math.abs(d-commonRadius)>Math.min(context.precision,commonRadius*1e-6))return fail();
  const coordinateScale=Math.max(...a.center.map(Math.abs),...b.center.map(Math.abs));
  if(coordinateScale*Number.EPSILON>extent*1e-12)return fail();
  const nd=d/extent,ra=a.radius/extent,rb=b.radius/extent;
  if(Math.min(nd,ra,rb)<1e-4)return fail();
  const along=(ra*ra-rb*rb+nd*nd)/(2*nd),h2=ra*ra-along*along;
  if(!Number.isFinite(h2)||Math.abs(h2)<1e-12)return fail();
  if(h2<0)continue;
  const h=Math.sqrt(h2),ux=dx/d,uy=dy/d;
  for(const sign of [-1,1]){
   const x=along*ux-sign*h*uy,y=along*uy+sign*h*ux;
   if(!Number.isFinite(x)||!Number.isFinite(y))return fail();
   if(within(a,x,y)&&within(b,x-nd*ux,y-nd*uy))throw new IfcStepError('geometry.profile-curve','Intersecting circular profile arcs are unsupported');
  }
 }
 const total=arcs.reduce((n,a)=>n+a.steps,0);
 if(!Number.isSafeInteger(total)||total>policy.maxSegments||18*total>maxValues)throw new IfcStepError('geometry.limit','Three-arc profile exceeds original curve or mesh grant');
 const points:RingPoint[]=[];
 for(let j=0;j<3;j++){
  const arc=arcs[j]!,start=trim[j]!.a*context.angleScale;
  for(let i=0;i<arc.steps;i++){yield;const point=arc.at(start+arc.span*i/arc.steps);if(point.some(n=>!Number.isFinite(n)))return fail();points.push(point);}
 }
 const origin=points[0]!;let extent=0;
 for(const point of points){yield;extent=Math.max(extent,Math.abs(point[0]-origin[0]),Math.abs(point[1]-origin[1]));}
 if(!(extent>0)||!Number.isFinite(extent))return fail();
 for(let i=0;i<points.length;i++){
  yield;
  const a=points[(i+points.length-1)%points.length]!,b=points[i]!,c=points[(i+1)%points.length]!;
  const x=(b[0]-a[0])/extent,y=(b[1]-a[1])/extent,u=(c[0]-b[0])/extent,v=(c[1]-b[1])/extent;
  if(!(x*v-y*u>128*Number.EPSILON))return fail();
 }
 return points;
}

/** 🥧 Evaluate a bounded ellipse arc followed by its two directed radii. */
function* compositeEllipseSectorSteps(graph:IfcGeometryGraph,trim:{basis:IfcEntity;a:number;b:number;same:'T'|'F'}[],frame:IfcMatrix,scale:number,policy:IfcCurveSampling,maxValues:number,context:{angleScale:number;precision:number;allowRecovery?:boolean;recovery?:{trim:bigint;segment:bigint}},recovered=false):IfcIoSteps<RingPoint[]>{
 const fail=():never=>{throw new IfcStepError('geometry.profile-curve','A conforming ellipse arc and two directed center-to-arc radii with bounded endpoints are required');};
 if(trim.length!==3||trim[0]!.same!=='T'||trim[1]!.same!==(recovered?'T':'F')||trim[2]!.same!=='T')return fail();
 if(!(context.angleScale>0)||!Number.isFinite(context.angleScale)||!(context.precision>0)||!Number.isFinite(context.precision))return fail();
 const [arc,first,last]=trim as [typeof trim[number],typeof trim[number],typeof trim[number]];
 ifcGeometryEntity(arc.basis,['IFCELLIPSE']);
 const position=yield* ifcGeometryFieldSteps(graph,arc.basis,'IFCCONIC','Position');
 if(graph.ref(position).name!=='IFCAXIS2PLACEMENT2D')return fail();
 const basis=graph.axis(position);
 const x=ifcNumber(yield* ifcGeometryFieldSteps(graph,arc.basis,'IFCELLIPSE','SemiAxis1'));
 const y=ifcNumber(yield* ifcGeometryFieldSteps(graph,arc.basis,'IFCELLIPSE','SemiAxis2'));
 if(![x,y].every(value=>value>0&&Number.isFinite(value*scale)&&value*scale>=2**-1022))return fail();
 const tau=2*Math.PI,start=arc.a*context.angleScale,end=arc.b*context.angleScale,span=((end-start)%tau+tau)%tau;
 if(!Number.isFinite(start)||!Number.isFinite(end)||Math.abs(start)>tau||Math.abs(end)>tau||!(span>0&&span<Math.PI))return fail();
 const at=(t:number):RingPoint=>ifcTransform(basis,[x*Math.cos(t),y*Math.sin(t),0]);
 const center:RingPoint=[basis[12],basis[13],0],a=at(start),b=at(start+span),combined=ifcMultiply(frame,basis);
 const worldRadius=circleBasisRadius(1,[combined[0]*x*scale,combined[1]*x*scale,combined[2]*x*scale],[combined[4]*y*scale,combined[5]*y*scale,combined[6]*y*scale]);
 if(worldRadius===undefined)return fail();
 const tolerance=Math.max(policy.absoluteChordErrorMetres,policy.relativeChordError*worldRadius);
 const near=(p:RingPoint,q:RingPoint)=>{
  const dx=p[0]-q[0],dy=p[1]-q[1],distance=Math.hypot(dx,dy);
  const world=Math.hypot(frame[0]*dx+frame[4]*dy,frame[1]*dx+frame[5]*dy,frame[2]*dx+frame[6]*dy)*scale;
  return Number.isFinite(distance)&&Number.isFinite(world)&&distance<=context.precision&&world<=tolerance;
 };
 const endpoints:RingPoint[]=[];
 for(const line of [first,last]){
  yield;
  ifcGeometryEntity(line.basis,['IFCLINE']);
  if(line.a!==0||!(line.b>line.a))return fail();
  const origin=graph.ref(yield* ifcGeometryFieldSteps(graph,line.basis,'IFCLINE','Pnt'));
  ifcGeometryEntity(origin,['IFCCARTESIANPOINT']);
  const xy=ifcAggregate(yield* ifcGeometryFieldSteps(graph,origin,'IFCCARTESIANPOINT','Coordinates'));
  if(xy.length!==2)return fail();
  const point:RingPoint=[ifcNumber(xy[0]),ifcNumber(xy[1]),0];
  if(point[0]!==center[0]||point[1]!==center[1])return fail();
  const vector=graph.ref(yield* ifcGeometryFieldSteps(graph,line.basis,'IFCLINE','Dir'));
  ifcGeometryEntity(vector,['IFCVECTOR']);
  const orientation=yield* ifcGeometryFieldSteps(graph,vector,'IFCVECTOR','Orientation'),direction=graph.ref(orientation);
  ifcGeometryEntity(direction,['IFCDIRECTION']);
  if(ifcAggregate(yield* ifcGeometryFieldSteps(graph,direction,'IFCDIRECTION','DirectionRatios')).length!==2)return fail();
  const unit=ifcNormalizeDirection(graph.vector(orientation)),magnitude=ifcNumber(yield* ifcGeometryFieldSteps(graph,vector,'IFCVECTOR','Magnitude'));
  if(!(magnitude>0)||!Number.isFinite(magnitude))return fail();
  endpoints.push([point[0]+line.b*magnitude*unit[0],point[1]+line.b*magnitude*unit[1],0]);
 }
 if(recovered){
  const routes:{first:boolean;last:boolean}[]=[];
  for(const firstReverse of [false,true])for(const lastReverse of [false,true]){
   const firstStart=firstReverse?endpoints[0]!:center,firstEnd=firstReverse?center:endpoints[0]!;
   const lastStart=lastReverse?endpoints[1]!:center,lastEnd=lastReverse?center:endpoints[1]!;
   if(near(b,firstStart)&&near(firstEnd,lastStart)&&near(lastEnd,a))routes.push({first:firstReverse,last:lastReverse});
  }
  if(routes.length!==1||!routes[0]!.first||routes[0]!.last)return fail();
 }else if(!near(b,endpoints[0]!)||!near(a,endpoints[1]!))return fail();
 const count=ifcCircleSegments(worldRadius,policy),steps=Math.ceil(span*count/tau),total=steps+2;
 if(!Number.isSafeInteger(total)||steps<2||total>policy.maxSegments||18*total>maxValues)throw new IfcStepError('geometry.limit','Ellipse sector exceeds original curve or mesh grant');
 const result:RingPoint[]=[];
 for(let i=0;i<=steps;i++){yield;const point=i===0?a:i===steps?b:at(start+span*i/steps);if(point.some(value=>!Number.isFinite(value)))return fail();result.push(point);}
 result.push(center);return result;
}
