/** 📌 Proves a straight native section station is owned by the selected occurrence. */
import {ifcIsSubtype} from "../🧬️schema/📚️catalog/🟦️.ts";
import type {IfcEntity,IfcSnapshot,IfcValue} from "../🧬️schema/📸️snapshot/🟦️.ts";
import type {IfcDiff} from "../🧬️schema/🔺️diff/🟦️.ts";
import {ifcCheckpoint,ifcNumber,ifcReal,type IfcIoControl} from "../🚪️io/step.ts";
import {declaredField,entityValues} from "./model-fields.ts";

interface Station {readonly id:bigint;readonly index:number;readonly value:number}
export interface IfcSectionStationEdit {
  readonly product:bigint;
  readonly item:bigint;
  readonly directrix:bigint;
  readonly length:number;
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
  const item=direct(only(field(representation,"ITEMS")),"IFCSECTIONEDSOLIDHORIZONTAL");
  if(!definition||!representation||item?.id!==itemId)return;
  const name=field(representation,"REPRESENTATIONIDENTIFIER");
  if(name?.kind!=="string"||name.value.toUpperCase()!=="BODY")return;
  const directrix=direct(field(item,"DIRECTRIX"),"IFCPOLYLINE");
  if(!directrix)return;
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
  const length=Math.hypot(to[0]-from[0],to[1]-from[1]);
  if(!Number.isFinite(length)||length<=0)return;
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
  if(!start||!end||!validRange(length,start.value,end.value))return;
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
  return {product:productId,item:itemId,directrix:directrix.id,length,stations:[start,end]};
}

/** 🔁 Builds a single reversible native command that changes only the two distance slots. */
export function sectionStationDiff(proof:IfcSectionStationEdit,values:readonly number[]):IfcDiff {
  const [start,end]=values;
  if(values.length!==2||start===undefined||end===undefined||!validRange(proof.length,start,end))
    throw Error("section.station-range");
  const modified=proof.stations.flatMap((station,i)=>{
    const number=values[i]!;
    if(number===station.value)return [];
    const value:IfcValue={kind:"typedValue",value:{name:"IFCLENGTHMEASURE",items:[ifcReal(number)]}};
    return [{id:station.id,diff:{args:{modified:[{index:station.index,value}]}}}];
  });
  return {entities:{modified}};
}
