/** 🧷 Fences native source length units to a captured IFC4 column snapshot. */
import {decodeIfc4} from "./🟦️.ts";
import {Ifc4GeometryGraph} from "../🧬️schema/📐️geometry/📖️reader/🟦️.ts";
import {proveIfc4ProjectMeasureUnit} from "./project-measure-unit.ts";
import type {IfcSnapshot,IfcValue} from "../🧬️schema/📸️snapshot/🟦️.ts";
import {proveExactIfc4LengthUnit} from "./exact-project-length.ts";import {nativeDepthConversion,readDepthLengthUnit} from "../../../../../🔎️details/✏️edit/depth-length-unit.ts";
type Control={signal:AbortSignal;yieldControl:()=>Promise<void>;progress:(phase:string,completed:number,total:number)=>void};
function fail():never{throw Error('ifc.depth.unit');}function ref(value:IfcValue|undefined):bigint{if(value?.kind!=='reference')return fail();return value.value;}
const serial=(value:unknown)=>JSON.stringify(value,(_key,v)=>typeof v==='bigint'?{bigint:v.toString()}:v);
/** 📏 Uses native source evidence and the current snapshot before returning a column unit. */
export async function proveColumnLengthUnit(snapshot:IfcSnapshot,source:string,revision:string,current:()=>string,control:Control){
 const rows=snapshot.entities,length=rows.length;if(!revision||length<1||length>32768||typeof source!=='string'||source.length<1)fail();const check=()=>{control.signal.throwIfAborted();if(current()!==revision||snapshot.entities!==rows||rows.length!==length)throw Error('ifc.depth.stale');};check();
 let work=0;const step=()=>{if(++work>1000000)fail();if(work%256===0){check();control.progress('column-unit-fence-census',work,0);return control.yieldControl().then(check)}};
 const large=length>4096;
 if(large){
  if(source.length>2097152)fail();
  for(let i=0;i<source.length;i+=4096){check();control.progress('column-unit-fence-input',i,source.length);await control.yieldControl();}
  if(new TextEncoder().encode(source).length>2097152)fail();
 }
 check();
 let last=0;const native=decodeIfc4(source,{...(large?{maxInputLength:2097152,maxWork:16000000,maxDepth:64}:{}),progress:(work,budget)=>{check();if(work-last>=8192){last=work;control.progress('column-unit-fence-decode',work,budget);}return !control.signal.aborted;}});check();if(!native.entities.length||native.entities.length>32768)fail();const nativeGraph=new Ifc4GeometryGraph(native),sourceMap=new Map<bigint,typeof native.entities[number]>(),liveMap=new Map<bigint,typeof rows[number]>(),nativeProjects:typeof native.entities=[],projects:typeof rows=[];
 for(const e of native.entities){if(sourceMap.has(e.id))fail();sourceMap.set(e.id,e);if(e.name==='IFCPROJECT'||e.complex?.some(c=>c.name==='IFCPROJECT'))nativeProjects.push(e);const pending=step();if(pending)await pending;}
 for(const e of rows){if(liveMap.has(e.id))fail();liveMap.set(e.id,e);if(e.name==='IFCPROJECT'||e.complex?.some(c=>c.name==='IFCPROJECT'))projects.push(e);const pending=step();if(pending)await pending;}
 if(nativeProjects.length!==1||nativeProjects[0]!.name!=='IFCPROJECT'||nativeProjects[0]!.complex?.length)fail();const nativeProject=nativeProjects[0]!,assignmentId=ref(nativeProject.args[8]),assignment=sourceMap.get(assignmentId);if(!assignment||assignment.name!=='IFCUNITASSIGNMENT'||assignment.args[0]?.kind!=='aggregate')fail();let declared:typeof assignment|undefined;for(const item of assignment.args[0].value){const entry=sourceMap.get(ref(item));if(!entry||entry.complex?.length)fail();if(entry.args[1]?.kind==='enum'&&entry.args[1].value==='LENGTHUNIT'){if(declared)fail();declared=entry;}const pending=step();if(pending)await pending;}if(!declared)fail();
 const sourceSi=declared.name==='IFCSIUNIT'?await proveIfc4ProjectMeasureUnit(nativeGraph,'length',revision,current,control.signal,control.yieldControl,control.progress):undefined,exact=sourceSi?undefined:await proveExactIfc4LengthUnit(source,{...control,checkCurrent:check}),projectId=sourceSi?.project??exact!.projectId,unitId=sourceSi?.unit??exact!.unitId;if(projectId!==nativeProject.id||unitId!==declared.id)fail();check();
 if(projects.length!==1||projects[0]!.id!==projectId||projects[0]!.name!=='IFCPROJECT'||projects[0]!.complex?.length||ref(projects[0]!.args[8])!==assignmentId)fail();
 const ids=new Set<bigint>([assignmentId,unitId]);for(const item of assignment.args[0].value){ids.add(ref(item));const pending=step();if(pending)await pending;}if(exact){ids.add(exact.siUnitId);for(const factor of exact.factors){ids.add(factor.unitId);ids.add(factor.measureId);ids.add(factor.nextId);const owner=sourceMap.get(factor.unitId);if(!owner)fail();ids.add(ref(owner.args[0]));}for(const offset of exact.offsets)ids.add(offset.unitId);}
 let count=0;for(const id of ids){const a=sourceMap.get(id),b=liveMap.get(id);if(!a||!b||serial(a)!==serial(b))fail();if(++count%128===0){check();control.progress('column-unit-fence',count,ids.size);await control.yieldControl();check();}}check();
 if(sourceSi){const si=await proveIfc4ProjectMeasureUnit(new Ifc4GeometryGraph(snapshot),'length',revision,current,control.signal,control.yieldControl,control.progress);check();if(si.project!==sourceSi.project||si.unit!==sourceSi.unit||si.scale10!==sourceSi.scale10)fail();const unit=readDepthLengthUnit({kind:'si',scale10:si.scale10});if(!unit)fail();return {unitId:si.unit,unit};}
 if(!exact)fail();const unit=nativeDepthConversion(exact.unitName,exact.numerator,exact.denominator);if(!unit)fail();check();return {unitId:exact.unitId,unit};
}
