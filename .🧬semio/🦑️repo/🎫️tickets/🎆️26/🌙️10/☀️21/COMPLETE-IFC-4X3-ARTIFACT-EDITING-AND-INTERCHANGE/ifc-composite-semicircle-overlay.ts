import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {dirname,resolve} from 'node:path';
import {plugin} from 'bun';
const root=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io');
export const geometry=resolve(root,'geometry.ts'),polyline=resolve(root,'geometry/polyline.ts');
export const pins=new Map([[geometry,'cc29edf7e0edaa420daa9dbc0e2da7a3d4077817bfc9331cb882119f8d058f09'],[polyline,'f9845ed6f7dfa136563ab4ef958d33691e2db55f79cd940854cb30c3d87c1144']]);
const replace=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error('semicircle anchor: '+a);return s.replace(a,b);};
export function geometrySource(s:string){
 s=replace(s,'import {ifcGeometryVectorSteps} from \'./geometry/vector.ts\';','import {ifcGeometryVectorSteps} from \'./geometry/vector.ts\';\nimport {ifcGeometryEntity,ifcGeometryFieldSteps} from "./geometry/source.ts";');
 s=replace(s,'scale:number,policy:IfcCurveSampling,maxValues:number):IfcIoSteps<Pick<IfcTriangleMesh,"positions"|"indices">>{','scale:number,policy:IfcCurveSampling,maxValues:number,composite?:{angleScale:number;precision:number}):IfcIoSteps<Pick<IfcTriangleMesh,"positions"|"indices">>{');
 s=replace(s,'default: return ifcPolylineExtrusionSteps(graph,item,frame,scale,policy,maxValues);','default: return ifcPolylineExtrusionSteps(graph,item,frame,scale,policy,maxValues,composite);');
 s=replace(s,'if(item.name==="IFCEXTRUDEDAREASOLID"){const mesh=await runIfcIoSteps(ifcExtrudedAreaSteps(graph,item,frame,scale,captured.curveSampling,remainingValues),control,"extrusions");',`if(item.name==="IFCEXTRUDEDAREASOLID"){
            let composite:{angleScale:number;precision:number}|undefined;
            const profile=graph.ref(item.args[0]);
            if(profile.name==='IFCARBITRARYCLOSEDPROFILEDEF'&&graph.ref(profile.args[2]).name==='IFCCOMPOSITECURVE'){
              if(top.id!==item.id)throw new IfcStepError('geometry.profile-curve','Mapped composite profile precision is not yet resolved');
              ifcGeometryEntity(parent,['IFCGEOMETRICREPRESENTATIONCONTEXT']);
              const precisionValue=await runIfcIoSteps(ifcGeometryFieldSteps(graph,parent,'IFCGEOMETRICREPRESENTATIONCONTEXT','Precision'),control,'profile-precision');
              const precision=ifcNumber(precisionValue);
              if(!(precision>0)||!Number.isFinite(precision))throw new IfcStepError('geometry.profile-precision','Positive declared context precision required');
              angleScale??=await ifcPlaneAngleScale(graph,control);
              composite={angleScale,precision};
            }
            const mesh=await runIfcIoSteps(ifcExtrudedAreaSteps(graph,item,frame,scale,captured.curveSampling,remainingValues,composite),control,"extrusions");`);return s;
}
export function polylineSource(s:string){
 s=replace(s,"import type {IfcEntity} from", "import type {IfcEntity,IfcValue} from");
 s=replace(s,'policy:IfcCurveSampling,maxValues:number):IfcIoSteps<Pick<IfcTriangleMesh,\'positions\'|\'indices\'>>{return yield* ifcPolylineExtrusionWriteSteps(graph,solid,world,scale,policy,maxValues,ifcArrayMeshWriterFactory(maxValues));}','policy:IfcCurveSampling,maxValues:number,composite?:{angleScale:number;precision:number}):IfcIoSteps<Pick<IfcTriangleMesh,\'positions\'|\'indices\'>>{return yield* ifcPolylineExtrusionWriteSteps(graph,solid,world,scale,policy,maxValues,ifcArrayMeshWriterFactory(maxValues),composite);}');
 s=replace(s,'maxValues:number,make:IfcMeshWriterFactory<T>):IfcIoSteps<T>{','maxValues:number,make:IfcMeshWriterFactory<T>,composite?:{angleScale:number;precision:number}):IfcIoSteps<T>{');
 s=replace(s,"if(curve.name==='IFCINDEXEDPOLYCURVE'){",`if(curve.name==='IFCCOMPOSITECURVE'){
   if(ordinal||!composite)throw new IfcStepError('geometry.profile-curve','Direct composite outer curve with declared units and context precision required');
   ifcGeometryEntity(profile,['IFCARBITRARYCLOSEDPROFILEDEF']);
   const outer=yield* ifcGeometryFieldSteps(graph,profile,'IFCARBITRARYCLOSEDPROFILEDEF','OuterCurve');
   if(graph.ref(outer).id!==curve.id)throw new IfcStepError('geometry.profile-curve','Declared outer curve required');
   const boundary=yield* compositeCircleSegmentSteps(graph,curve,frame,scale,policy,maxValues,composite);
   for(const point of boundary){yield;ring.push(points.length);points.push(point);}
  }else if(curve.name==='IFCINDEXEDPOLYCURVE'){`);
 s=replace(s,'if((angle||channel||tee)&&(!Number.isFinite(depth*scale)','if((angle||channel||tee||composite)&&(!Number.isFinite(depth*scale)');
 s=replace(s,'if(hollow||angle||channel||tee){const p=pointAt(a)','if(hollow||angle||channel||tee||composite){const p=pointAt(a)');
 return s+`\n/** 🌓 Evaluate a proven circle-and-chord boundary using declared parameter and context precision. */
function* compositeCircleSegmentSteps(graph:IfcGeometryGraph,curve:IfcEntity,frame:IfcMatrix,scale:number,policy:IfcCurveSampling,maxValues:number,context:{angleScale:number;precision:number}):IfcIoSteps<RingPoint[]>{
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
 if(segments.length!==2||self.kind!=='unset'&&(self.kind!=='enum'||!['F','U'].includes(self.value)))return fail();
 const trim:{basis:IfcEntity;a:number;b:number}[]=[];
 for(const ref of segments){
  yield;
  const segment=graph.ref(ref);
  ifcGeometryEntity(segment,['IFCCOMPOSITECURVESEGMENT']);
  const transition=yield* field(segment,'IFCSEGMENT','Transition');
  const same=yield* field(segment,'IFCCOMPOSITECURVESEGMENT','SameSense');
  if(transition.kind!=='enum'||transition.value!=='CONTINUOUS'||same.kind!=='enum'||same.value!=='T')return fail();
  const curve=graph.ref(yield* field(segment,'IFCCOMPOSITECURVESEGMENT','ParentCurve'));
  ifcGeometryEntity(curve,['IFCTRIMMEDCURVE']);
  const sense=yield* field(curve,'IFCTRIMMEDCURVE','SenseAgreement');
  const preference=yield* field(curve,'IFCTRIMMEDCURVE','MasterRepresentation');
  if(sense.kind!=='enum'||sense.value!=='T'||preference.kind!=='enum'||preference.value!=='PARAMETER')return fail();
  const a=parameter(yield* field(curve,'IFCTRIMMEDCURVE','Trim1'));
  const b=parameter(yield* field(curve,'IFCTRIMMEDCURVE','Trim2'));
  if(!Number.isFinite(a)||!Number.isFinite(b))return fail();
  trim.push({basis:graph.ref(yield* field(curve,'IFCTRIMMEDCURVE','BasisCurve')),a,b});
 }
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
}\n`;
}
export function register(){const sources=new Map([...pins].map(([path,hash])=>{const s=readFileSync(path,'utf8');if(createHash('sha256').update(s).digest('hex')!==hash)throw Error('semicircle preimage changed '+path);return[path,path===geometry?geometrySource(s):polylineSource(s)] as const;}));plugin({name:'composite-semicircle',setup(build){for(const [path,contents] of sources){const filter=new RegExp('^'+path.replace(/[.*+?^${}()|[\]\\]/g,'\\$&')+'$');build.onLoad({filter},()=>({contents,loader:'ts',resolveDir:dirname(path)}));}}});}
