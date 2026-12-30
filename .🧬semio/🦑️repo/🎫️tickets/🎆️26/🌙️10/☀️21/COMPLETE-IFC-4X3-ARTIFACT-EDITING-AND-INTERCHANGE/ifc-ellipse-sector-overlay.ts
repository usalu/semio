import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {dirname,resolve} from 'node:path';
import {plugin} from 'bun';
export const path=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry/polyline.ts');
export const pre='914b1b24e5d90954aa596375d6bc2eea6fa3611093a69e58254d182639f60718';
const replace=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error('ellipse sector anchor '+a);return s.replace(a,b);};
export function sectorSource(s:string){
 s=replace(s,'const trim:{basis:IfcEntity;a:number;b:number}[]=[];','const trim:{basis:IfcEntity;a:number;b:number;same:"T"|"F"}[]=[];');
 s=replace(s,"if(transition.kind!=='enum'||transition.value!=='CONTINUOUS'||same.kind!=='enum'||same.value!=='T')return fail();","if(transition.kind!=='enum'||transition.value!=='CONTINUOUS'||same.kind!=='enum'||!['T','F'].includes(same.value))return fail();");
 s=replace(s,"trim.push({basis:graph.ref(yield* field(curve,'IFCTRIMMEDCURVE','BasisCurve')),a,b});","trim.push({basis:graph.ref(yield* field(curve,'IFCTRIMMEDCURVE','BasisCurve')),a,b,same:same.value as 'T'|'F'});");
 s=replace(s,' if(trim.length===3)return yield* compositeThreeArcSteps(graph,trim,frame,scale,policy,maxValues,context);',` if(trim.length===3&&trim[0]!.basis.name==='IFCELLIPSE')return yield* compositeEllipseSectorSteps(graph,trim,frame,scale,policy,maxValues,context);
 if(trim.some(part=>part.same!=='T'))return fail();
 if(trim.length===3)return yield* compositeThreeArcSteps(graph,trim,frame,scale,policy,maxValues,context);`);
 return s+`
/** 🥧 Evaluate a bounded ellipse arc followed by its two directed radii. */
function* compositeEllipseSectorSteps(graph:IfcGeometryGraph,trim:{basis:IfcEntity;a:number;b:number;same:'T'|'F'}[],frame:IfcMatrix,scale:number,policy:IfcCurveSampling,maxValues:number,context:{angleScale:number;precision:number}):IfcIoSteps<RingPoint[]>{
 const fail=():never=>{throw new IfcStepError('geometry.profile-curve','A conforming ellipse arc and two directed center-to-arc radii with bounded endpoints are required');};
 if(trim.length!==3||trim[0]!.same!=='T'||trim[1]!.same!=='F'||trim[2]!.same!=='T')return fail();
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
 if(!near(b,endpoints[0]!)||!near(a,endpoints[1]!))return fail();
 const count=ifcCircleSegments(worldRadius,policy),steps=Math.ceil(span*count/tau),total=steps+2;
 if(!Number.isSafeInteger(total)||steps<2||total>policy.maxSegments||18*total>maxValues)throw new IfcStepError('geometry.limit','Ellipse sector exceeds original curve or mesh grant');
 const result:RingPoint[]=[];
 for(let i=0;i<=steps;i++){yield;const point=i===0?a:i===steps?b:at(start+span*i/steps);if(point.some(value=>!Number.isFinite(value)))return fail();result.push(point);}
 result.push(center);return result;
}
`;
}
export function register(){const s=readFileSync(path,'utf8');if(createHash('sha256').update(s).digest('hex')!==pre)throw Error('ellipse sector preimage changed');const contents=sectorSource(s);plugin({name:'ellipse-sector',setup(build){const filter=new RegExp('^'+path.replace(/[.*+?^${}()|[\]\\]/g,'\\$&')+'$');build.onLoad({filter},()=>({contents,loader:'ts',resolveDir:dirname(path)}));}});}
