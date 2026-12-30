/** 🏷️ Author a single custom IFC4.3 property through one sparse transaction. */
import type { IfcEntity, IfcSnapshot, IfcValue } from "../📸️snapshot/🟦️.ts";
import type { IfcDiff } from "../🔺️diff/🟦️.ts";
import { ifcAttributeDeclarations, ifcIsSubtype } from "../📚️catalog/🟦️.ts";
import { ifcReal } from "../../🚪️io/step.ts";
import type { IfcIoSteps } from "../../🚪️io/control.ts";

export type Ifc4x3PropertyValue =
  | {type:"IFCLABEL"|"IFCIDENTIFIER"|"IFCTEXT";value:string}
  | {type:"IFCINTEGER";value:bigint}
  | {type:"IFCREAL";value:number}
  | {type:"IFCBOOLEAN";value:boolean}
  | {type:"IFCLOGICAL";value:"T"|"F"|"U"};
export interface Ifc4x3PropertyAuthoring {
  objectId:bigint;
  setName:string;
  propertyName:string;
  value:Ifc4x3PropertyValue;
  guids:{set:string;relation:string};
}
const maxId=18446744073709551615n;
const guidShape=/^[0-3][0-9A-Za-z_$]{21}$/;
const plain=(value:unknown,keys:readonly string[]):boolean=>value!==null&&typeof value==="object"&&Object.getPrototypeOf(value)===Object.prototype&&Reflect.ownKeys(value).length===keys.length&&keys.every(key=>{const descriptor=Object.getOwnPropertyDescriptor(value,key);return !!descriptor&&"value" in descriptor;});
const reference=(id:bigint):IfcValue=>({kind:"reference",value:id});
const string=(value:string):IfcValue=>({kind:"string",value});
const aggregate=(value:IfcValue[]):IfcValue=>({kind:"aggregate",value});
const label=(value:unknown,nonempty=false):value is string=>{
  if(typeof value!=="string"||nonempty&&!value.length)return false;
  let length=0;for(const character of value){const code=character.codePointAt(0)!;if(++length>255||code>=0xd800&&code<=0xdfff)return false;}return true;
};
const attribute=(entity:IfcEntity,name:string):IfcValue|undefined=>{
  const attributes=ifcAttributeDeclarations(entity.name),index=attributes?.findIndex(field=>field.name===name)??-1;
  return index<0?undefined:entity.args[index];
};
const idOf=(value:IfcValue|undefined)=>value?.kind==="reference"?value.value:undefined;
const textOf=(value:IfcValue|undefined)=>value?.kind==="string"?value.value:undefined;
function* scalar(value:Ifc4x3PropertyValue):IfcIoSteps<IfcValue> {
  if(!plain(value,["type","value"]))throw Error("property.value");
  let inner:IfcValue;
  switch(value.type){
    case "IFCLABEL":if(!label(value.value))throw Error("property.value");inner=string(value.value);break;
    case "IFCIDENTIFIER":
    case "IFCTEXT": {
      if(typeof value.value!=="string")throw Error("property.value");
      let length=0;
      for(const character of value.value){
        yield;
        const code=character.codePointAt(0)!;
        if(code>=0xd800&&code<=0xdfff)throw Error("property.text-unicode");
        if(value.type==="IFCIDENTIFIER"&&++length>255)throw Error("property.identifier-width");
      }
      inner=string(value.value);
      break;
    }
    case "IFCINTEGER":if(typeof value.value!=="bigint"||value.value< -9223372036854775808n||value.value>9223372036854775807n)throw Error("property.value");inner={kind:"integer",value:value.value};break;
    case "IFCREAL":if(typeof value.value!=="number"||!Number.isFinite(value.value))throw Error("property.value");inner=ifcReal(value.value);break;
    case "IFCBOOLEAN":if(typeof value.value!=="boolean")throw Error("property.value");inner={kind:"enum",value:value.value?"T":"F"};break;
    case "IFCLOGICAL":if(value.value!=="T"&&value.value!=="F"&&value.value!=="U")throw Error("property.value");inner={kind:"enum",value:value.value};break;
    default:throw Error("property.value");
  }
  return {kind:"typedValue",value:{name:value.type,items:[inner]}};
}
function entity(id:bigint,name:string,fields:Record<string,IfcValue>):IfcEntity {
  const declaration=ifcAttributeDeclarations(name);if(!declaration)throw Error("property.declaration");
  const args=declaration.map(field=>{
    const value=fields[field.name];if(value!==undefined)return value;
    if(field.derived)return{kind:"derived"} as IfcValue;
    if(field.optional)return{kind:"unset"} as IfcValue;
    throw Error("property.required");
  });
  for(const key of Object.keys(fields))if(!declaration.some(field=>field.name===key))throw Error("property.declaration");
  return{id,name,args,complex:[]};
}
function* containsReference(value:IfcValue|undefined,id:bigint):IfcIoSteps<boolean> {
  const stack:{iterator:Iterator<IfcValue>;owner?:object}[]=[];if(value)stack.push({iterator:[value].values()});const active=new Set<object>();
  while(stack.length){yield;const frame=stack[stack.length-1]!,step=frame.iterator.next();if(step.done){stack.pop();if(frame.owner)active.delete(frame.owner);continue;}const item=step.value;
    if(item.kind==="reference"&&item.value===id)return true;
    if(item.kind==="aggregate"||item.kind==="typedValue"){
      if(active.has(item))throw Error("property.ownership");active.add(item);
      stack.push({iterator:(item.kind==="aggregate"?item.value:item.value.items).values(),owner:item});
    }
  }
  return false;
}
/** 🧵️ Validate occurrence ownership and produce an atomic diff without mutating the source graph. */
export function* createIfc4x3PropertyDiffSteps(snapshot:IfcSnapshot,input:Ifc4x3PropertyAuthoring):IfcIoSteps<IfcDiff>{
  const schema=snapshot.header.fileSchema;
  if(schema.length!==1||schema[0]?.kind!=="aggregate"||schema[0].value.length!==1||schema[0].value[0]?.kind!=="string"||schema[0].value[0].value!=="IFC4X3_ADD2")throw Error("property.schema");
  if(!plain(input,["objectId","setName","propertyName","value","guids"])||typeof input.objectId!=="bigint"||input.objectId<1n||!label(input.setName,true)||!label(input.propertyName,true)||!plain(input.guids,["set","relation"])||typeof input.guids.set!=="string"||typeof input.guids.relation!=="string"||!guidShape.test(input.guids.set)||!guidShape.test(input.guids.relation)||input.guids.set===input.guids.relation)throw Error("property.input");
  if(input.setName.startsWith("Pset_")||input.setName.startsWith("Qto_"))throw Error("property.reserved-set");
  const objectId=input.objectId,setName=input.setName,propertyName=input.propertyName,guids={...input.guids},nominal=yield* scalar(input.value);
  const records=new Map<bigint,IfcEntity>(),relations:IfcEntity[]=[],types:IfcEntity[]=[];let maximum=0n;
  for(const row of snapshot.entities){yield;
    if(records.has(row.id))throw Error("property.identity");
    records.set(row.id,row);if(row.id>maximum)maximum=row.id;
    if(row.name==="IFCRELDEFINESBYPROPERTIES")relations.push(row);
    if(row.name==="IFCRELDEFINESBYTYPE")types.push(row);
  }
  const object=records.get(objectId);if(!object||!ifcIsSubtype(object.name,"IFCOBJECT")||object.complex?.length)throw Error("property.occurrence");
  const resolve=(id:bigint|undefined)=>id===undefined?undefined:records.get(id);
  let selected:IfcEntity|undefined,selectedRelation:IfcEntity|undefined;
  for(const relation of relations){yield;
    const related=attribute(relation,"RelatedObjects");if(related?.kind!=="aggregate")throw Error("property.ownership");
    let includes=false;
    for(const entry of related.value){yield;if(entry.kind!=="reference")throw Error("property.ownership");if(entry.value===objectId)includes=true;}
    if(!includes)continue;
    const target=attribute(relation,"RelatingPropertyDefinition");
    if(target?.kind!=="reference")throw Error("property.ambiguous-set");
    const set=resolve(target.value);if(!set||!ifcIsSubtype(set.name,"IFCPROPERTYSETDEFINITION"))throw Error("property.ownership");
    if(textOf(attribute(set,"Name"))!==setName)continue;
    if(set.name!=="IFCPROPERTYSET"||selected)throw Error("property.ambiguous-set");
    if(related.value.length!==1)throw Error("property.shared-set");
    selected=set;selectedRelation=relation;
  }
  let typeRelations=0;
  for(const relation of types){yield;
    const related=attribute(relation,"RelatedObjects");if(related?.kind!=="aggregate")throw Error("property.type-ownership");
    let includes=false;for(const entry of related.value){yield;if(entry.kind!=="reference")throw Error("property.type-ownership");if(entry.value===objectId)includes=true;}
    if(!includes)continue;
    if(++typeRelations>1)throw Error("property.type-ownership");
    const type=resolve(idOf(attribute(relation,"RelatingType")));
    if(!type||!ifcIsSubtype(type.name,"IFCTYPEOBJECT"))throw Error("property.type-ownership");
    const sets=attribute(type,"HasPropertySets");
    if(sets?.kind==="unset")continue;
    if(sets?.kind!=="aggregate")throw Error("property.type-ownership");
    for(const ref of sets.value){yield;const set=resolve(idOf(ref));if(!set||!ifcIsSubtype(set.name,"IFCPROPERTYSETDEFINITION"))throw Error("property.type-ownership");if(textOf(attribute(set,"Name"))===setName)throw Error("property.inherited-set");}
  }
  if(selected){
    for(const relation of relations){yield;if(relation.id===selectedRelation!.id)continue;
      if(yield* containsReference(attribute(relation,"RelatingPropertyDefinition"),selected.id))throw Error("property.shared-set");
    }
    for(const row of snapshot.entities){yield;if(!ifcIsSubtype(row.name,"IFCTYPEOBJECT"))continue;
      if(yield* containsReference(attribute(row,"HasPropertySets"),selected.id))throw Error("property.shared-set");
    }
    const items=attribute(selected,"HasProperties");if(items?.kind!=="aggregate"||!items.value.length)throw Error("property.ownership");
    const existing:IfcValue[]=[],ids=new Set<bigint>();
    for(const value of items.value){yield;const property=resolve(idOf(value));if(!property||!ifcIsSubtype(property.name,"IFCPROPERTY")||ids.has(property.id))throw Error("property.ownership");ids.add(property.id);const name=textOf(attribute(property,"Name"));if(name===undefined)throw Error("property.ownership");if(name===propertyName)throw Error("property.duplicate");existing.push(value);}
    if(maximum>=maxId)throw Error("property.id-overflow");
    const property=entity(maximum+1n,"IFCPROPERTYSINGLEVALUE",{Name:string(propertyName),NominalValue:nominal});
    const index=ifcAttributeDeclarations(selected.name)!.findIndex(field=>field.name==="HasProperties");
    return{entities:{added:[{index:snapshot.entities.length,entity:property}],modified:[{id:selected.id,diff:{args:{modified:[{index,value:aggregate([...existing,reference(property.id)])}]}}}]}};
  }
  for(const row of snapshot.entities){yield;
    if(ifcIsSubtype(row.name,"IFCROOT")){const guid=textOf(attribute(row,"GlobalId"));if(guid===guids.set||guid===guids.relation)throw Error("property.guid-collision");}
  }
  if(maximum+3n>maxId)throw Error("property.id-overflow");
  const property=entity(maximum+1n,"IFCPROPERTYSINGLEVALUE",{Name:string(propertyName),NominalValue:nominal});
  const set=entity(maximum+2n,"IFCPROPERTYSET",{GlobalId:string(guids.set),Name:string(setName),HasProperties:aggregate([reference(property.id)])});
  const relation=entity(maximum+3n,"IFCRELDEFINESBYPROPERTIES",{GlobalId:string(guids.relation),RelatedObjects:aggregate([reference(objectId)]),RelatingPropertyDefinition:reference(set.id)});
  return{entities:{added:[property,set,relation].map((item,index)=>({index:snapshot.entities.length+index,entity:item}))}};
}
