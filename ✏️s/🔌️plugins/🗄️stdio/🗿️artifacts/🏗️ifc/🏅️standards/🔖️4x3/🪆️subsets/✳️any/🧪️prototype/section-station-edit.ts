/** 📌 Proves native section stations are owned by the selected occurrence and fit the represented directrix. */
import {ifcIsSubtype} from "../🧬️schema/📚️catalog/🟦️.ts";
import type {IfcEntity,IfcSnapshot,IfcValue} from "../🧬️schema/📸️snapshot/🟦️.ts";
import type {IfcDiff} from "../🧬️schema/🔺️diff/🟦️.ts";
import {ifcCheckpoint,ifcNumber,ifcReal,type IfcIoControl} from "../🚪️io/step.ts";
import {declaredField,entityValues} from "./model-fields.ts";
import {IfcGeometryGraph,ifcMultiply} from "../🚪️io/geometry.ts";
import {captureIfcGeometryControl} from "../🚪️io/geometry/control.ts";
import {ifcGradientSectionRangeSteps,ifcFixedReferenceSteps} from "../🚪️io/geometry/sectioned-solid.ts";
import {gradientPathSteps} from "../🚪️io/geometry/gradient-path.ts";
import {captureIfcIoControlScope,IfcStepError,runIfcIoSteps} from "../🚪️io/control.ts";

interface Station {readonly id:bigint;readonly index:number;readonly value:number}
export interface IfcSectionStationEdit {
  readonly product:bigint;
  readonly item:bigint;
  readonly directrix:bigint;
  readonly length:number;
  readonly curvature?:number;
  readonly stations:readonly [Station,Station];
}

function reference(value:IfcValue|undefined):bigint|undefined {
  return value?.kind==="reference"?value.value:undefined;
}

function aggregate(value:IfcValue|undefined):readonly IfcValue[] {
  return value?.kind==="aggregate"?value.value:[];
}

function field(entity:IfcEntity|undefined,name:string):IfcValue|undefined {
  return entity&&declaredField(entity,name).value;
}

function finiteNumber(value:IfcValue|undefined):number|undefined {
  if(value?.kind!=="real"&&value?.kind!=="integer")return;
  const number=ifcNumber(value);
  return Number.isFinite(number)?number:undefined;
}

function validRange(length:number,start:number,end:number):boolean {
  return Number.isFinite(start)&&Number.isFinite(end)&&start>=0&&start<end&&end<=length;
}

async function gradientRange(snapshot:IfcSnapshot,product:IfcEntity,representation:IfcEntity,item:IfcEntity,directrix:IfcEntity,control:IfcIoControl) {
  const captured=captureIfcGeometryControl(control),scope=captureIfcIoControlScope(captured);
  return scope.run(async()=>{
    try{
      const graph=(await IfcGeometryGraph.capture(snapshot,scope.control)).artifact;
      if(!graph)return;
      const represented=graph.ref(representation.args[0]);
      const context=represented.name==="IFCGEOMETRICREPRESENTATIONSUBCONTEXT"?graph.ref(represented.args[6]):represented;
      const placement=await graph.placementAsync(field(product,"OBJECTPLACEMENT"),scope.control);
      const frame=ifcMultiply(graph.axis(context.args[4]),placement);
      const scale=await graph.lengthScaleAsync(scope.control);
      return await runIfcIoSteps(ifcGradientSectionRangeSteps(graph,item,directrix,representation,frame,scale,captured.curveSampling,scope.control.maxValues!),scope.control,"section-station-curve");
    }catch(error){
      scope.rethrowCallerFailure();
      if(!(error instanceof IfcStepError)||error.code==="io.cancelled")throw error;
    }
  });
}

export async function inspectSectionStationEdit(snapshot:IfcSnapshot,productId:bigint,itemId:bigint,control:IfcIoControl={}):Promise<IfcSectionStationEdit|undefined> {
  const entries=new Map<bigint,IfcEntity>();
  for(const [index,entry] of snapshot.entities.entries()){
    if(index%1024===0)await ifcCheckpoint(control,"section-station-entities",index,snapshot.entities.length);
    if(entries.has(entry.id))return;
    entries.set(entry.id,entry);
  }
  const direct=(value:IfcValue|undefined,kind:string):IfcEntity|undefined=>{
    const id=reference(value),entry=id===undefined?undefined:entries.get(id);
    return entry?.name===kind&&!entry.complex?.length?entry:undefined;
  };
  const only=(value:IfcValue|undefined):IfcValue|undefined=>{
    const items=aggregate(value);
    return items.length===1?items[0]:undefined;
  };
  const product=entries.get(productId);
  if(!product||product.complex?.length||!ifcIsSubtype(product.name,"IFCPRODUCT"))return;
  const definition=direct(field(product,"REPRESENTATION"),"IFCPRODUCTDEFINITIONSHAPE");
  const representation=direct(only(field(definition,"REPRESENTATIONS")),"IFCSHAPEREPRESENTATION");
  const item=direct(only(field(representation,"ITEMS")),"IFCSECTIONEDSOLIDHORIZONTAL")??direct(only(field(representation,"ITEMS")),"IFCFIXEDREFERENCESWEPTAREASOLID");
  if(!definition||!representation||item?.id!==itemId)return;
  const name=field(representation,"REPRESENTATIONIDENTIFIER");
  if(name?.kind!=="string"||name.value.toUpperCase()!=="BODY")return;
  if(item.name==="IFCFIXEDREFERENCESWEPTAREASOLID")return inspectFixedReferenceStation(snapshot,product,definition,representation,item,entries,control);
  const directrixField=field(item,"DIRECTRIX");
  const directrix=direct(directrixField,"IFCPOLYLINE")??direct(directrixField,"IFCGRADIENTCURVE");
  if(!directrix)return;
  let length:number|undefined,curvature:number|undefined;
  if(directrix.name==="IFCPOLYLINE"){
    const points=aggregate(field(directrix,"POINTS"));
    if(points.length!==2)return;
    const coordinates=(ref:IfcValue|undefined)=>{
      const point=direct(ref,"IFCCARTESIANPOINT"),values=aggregate(field(point,"COORDINATES"));
      if(values.length!==3)return;
      const [x,y,z]=values.map(finiteNumber);
      if(x===undefined||y===undefined||z===undefined)return;
      return [x,y,z] as const;
    };
    const from=coordinates(points[0]),to=coordinates(points[1]);
    if(!from||!to||from[2]!==to[2])return;
    length=Math.hypot(to[0]-from[0],to[1]-from[1]);
    if(!Number.isFinite(length)||length<=0)return;
  }
  const profiles=aggregate(field(item,"CROSSSECTIONS")),placements=aggregate(field(item,"CROSSSECTIONPOSITIONS"));
  if(profiles.length!==2||placements.length!==2)return;
  const owners=new Map<bigint,bigint>([[definition.id,product.id],[representation.id,definition.id],[item.id,representation.id]]);
  const stations:Station[]=[];
  for(const value of placements){
    const axes=direct(value,"IFCAXIS2PLACEMENTLINEAR");
    const location=direct(field(axes,"LOCATION"),"IFCPOINTBYDISTANCEEXPRESSION");
    if(!axes||!location||owners.has(axes.id)||owners.has(location.id)||
       field(axes,"AXIS")?.kind!=="unset"||field(axes,"REFDIRECTION")?.kind!=="unset"||
       reference(field(location,"BASISCURVE"))!==directrix.id||
       ["OFFSETLATERAL","OFFSETVERTICAL","OFFSETLONGITUDINAL"].some(name=>field(location,name)?.kind!=="unset"))return;
    const declared=declaredField(location,"DISTANCEALONG"),measure=declared.value;
    if(measure?.kind!=="typedValue"||measure.value.name!=="IFCLENGTHMEASURE"||measure.value.items.length!==1)return;
    const distance=finiteNumber(measure.value.items[0]);
    if(distance===undefined)return;
    owners.set(axes.id,item.id);
    owners.set(location.id,axes.id);
    stations.push({id:location.id,index:declared.index,value:distance});
  }
  const [start,end]=stations;
  if(!start||!end)return;
  const seen=new Set<bigint>();
  let visited=0;
  for(const entry of snapshot.entities){
    for(const value of entityValues(entry)){
      if(++visited%1024===0)await ifcCheckpoint(control,"section-station-owners",visited,0);
      if(value.kind!=="reference"||!owners.has(value.value))continue;
      if(owners.get(value.value)!==entry.id||seen.has(value.value))return;
      seen.add(value.value);
    }
  }
  control.signal?.throwIfAborted();
  if(seen.size!==owners.size)return;
  if(length===undefined){
    const range=await gradientRange(snapshot,product,representation,item,directrix,control);
    if(!range)return;
    ({length,curvature}=range);
  }
  const proof:IfcSectionStationEdit={product:productId,item:itemId,directrix:directrix.id,length,curvature,stations:[start,end]};
  return sectionStationIssue(proof,[start.value,end.value])?undefined:proof;
}

/** 📏 Returns the first native range or curvature constraint violated by a proposed interval. */
export function sectionStationIssue(proof:IfcSectionStationEdit,values:readonly number[]):"section.station-range"|"section.station-span"|undefined {
  const [start,end]=values;
  if(values.length!==2||start===undefined||end===undefined||!validRange(proof.length,start,end))
    return "section.station-range";
  if((end-start)*(proof.curvature??0)>Math.PI/3)return "section.station-span";
}

/** 🔁 Builds a single reversible native command that changes only the two distance slots. */
export function sectionStationDiff(proof:IfcSectionStationEdit,values:readonly number[]):IfcDiff {
  const issue=sectionStationIssue(proof,values);
  if(issue)throw Error(issue);
  const grouped=new Map<bigint,{index:number;value:IfcValue}[]>();
  for(const [i,station] of proof.stations.entries()){
    const number=values[i]!;if(number===station.value)continue;
    const modified=grouped.get(station.id)??[];
    modified.push({index:station.index,value:{kind:"typedValue",value:{name:"IFCLENGTHMEASURE",items:[ifcReal(number)]}}});grouped.set(station.id,modified);
  }
  return {entities:{modified:[...grouped].map(([id,modified])=>({id,diff:{args:{modified}}}))}};
}

/** 📍 Admits the two declared distance slots of an exclusively represented fixed-reference sweep. */
async function inspectFixedReferenceStation(snapshot:IfcSnapshot,product:IfcEntity,definition:IfcEntity,representation:IfcEntity,item:IfcEntity,entries:Map<bigint,IfcEntity>,control:IfcIoControl):Promise<IfcSectionStationEdit|undefined>{
 const directrixId=reference(field(item,"DIRECTRIX")),directrix=directrixId===undefined?undefined:entries.get(directrixId);
 if(!directrix||directrix.name!=="IFCGRADIENTCURVE"||directrix.complex?.length)return;
 const stations:Station[]=[];
 for(const name of ["STARTPARAM","ENDPARAM"]){const declared=declaredField(item,name),measure=declared.value;
  if(measure?.kind!=="typedValue"||measure.value.name!=="IFCLENGTHMEASURE"||measure.value.items.length!==1)return;
  const value=finiteNumber(measure.value.items[0]);if(value===undefined)return;
  stations.push({id:item.id,index:declared.index,value});
 }
 const owners=new Map<bigint,bigint>([[definition.id,product.id],[representation.id,definition.id],[item.id,representation.id]]),seen=new Set<bigint>();let visited=0;
 for(const entry of snapshot.entities)for(const value of entityValues(entry)){
  if(++visited%1024===0)await ifcCheckpoint(control,"section-station-owners",visited,0);
  if(value.kind!=="reference"||!owners.has(value.value))continue;
  if(owners.get(value.value)!==entry.id||seen.has(value.value))return;seen.add(value.value);
 }
 control.signal?.throwIfAborted();if(seen.size!==owners.size)return;
 const captured=captureIfcGeometryControl(control),scope=captureIfcIoControlScope(captured);
 return scope.run(async()=>{try{
  const graph=(await IfcGeometryGraph.capture(snapshot,scope.control)).artifact;if(!graph)return;
  const represented=graph.ref(representation.args[0]),context=represented.name==="IFCGEOMETRICREPRESENTATIONSUBCONTEXT"?graph.ref(represented.args[6]):represented;
  const placement=await graph.placementAsync(field(product,"OBJECTPLACEMENT"),scope.control),frame=ifcMultiply(graph.axis(context.args[4]),placement),scale=await graph.lengthScaleAsync(scope.control);
  await runIfcIoSteps(ifcFixedReferenceSteps(graph,item,frame,scale,captured.curveSampling,scope.control.maxValues!,representation),scope.control,"fixed-station-geometry");
  const precision=ifcNumber(field(context,"PRECISION"));
  const path=await runIfcIoSteps(gradientPathSteps(graph,directrix,precision,captured.curveSampling.maxSegments),scope.control,"section-station-curve");
  const proof:IfcSectionStationEdit={product:product.id,item:item.id,directrix:directrix.id,length:path.length,curvature:path.curvatureBound,stations:[stations[0]!,stations[1]!]};
  return sectionStationIssue(proof,stations.map(s=>s.value))?undefined:proof;
 }catch(error){scope.rethrowCallerFailure();if(!(error instanceof IfcStepError)||error.code==="io.cancelled")throw error;}});
}
