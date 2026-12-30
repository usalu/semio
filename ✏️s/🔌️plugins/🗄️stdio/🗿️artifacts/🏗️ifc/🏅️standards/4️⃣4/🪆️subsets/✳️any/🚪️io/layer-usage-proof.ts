/** 🧱 Inspect a bounded IFC4 layer-set usage in authored order. */
import {binary64Value} from "@semio-tech/framework/value/ieee754";
import {ifc4AttributeDeclarations} from "../🧬️schema/📚️catalog/🟦️.ts";
import {Ifc4GeometryGraph} from "../🧬️schema/📐️geometry/📖️reader/🟦️.ts";
import type {IfcEntity,IfcSnapshot,IfcValue} from "../🧬️schema/📸️snapshot/🟦️.ts";
import {proveIfc4ProjectMeasureUnit} from "./project-measure-unit.ts";
import type {TypeMaterialControl} from "./type-material-proof.ts";
import type {OwnedMaterialTokenField} from "./owned-material-tokens.ts";
export type MaterialTokenLookup=(id:bigint,field:OwnedMaterialTokenField,value:IfcValue|undefined)=>string|undefined;
const ref=(v:IfcValue|undefined)=>v?.kind==="reference"?v.value:undefined;
function slot(entity:IfcEntity,name:string,expected:string,list=false){
 const fields=ifc4AttributeDeclarations(entity.name),indices=fields?.flatMap((f,i)=>f.name===name&&!f.derived?[i]:[])??[];
 if(!fields||fields.length!==entity.args.length||indices.length!==1)throw Error("ifc.layer-usage.declaration");const index=indices[0]!,t=fields[index]!.typeExpr;
 if(list?t.kind!=="aggregate"||t.aggregate!=="LIST"||t.lower!==1||t.item?.kind!=="named"||t.item.name!==expected:t.kind!=="named"||t.name!==expected)throw Error("ifc.layer-usage.declaration");return index;
}
function numeric(value:IfcValue|undefined,nonnegative=false,positive=false,exact?:string):{value:string;precision:"source"|"binary64"}{
 const n=value?.kind==="real"?binary64Value(value.value):value?.kind==="integer"&&Number.isSafeInteger(Number(value.value))?Number(value.value):NaN;
 if(!Number.isFinite(n))throw Error("ifc.layer-usage.number");
 if(exact!==undefined){if(exact.length>4096||!/^[+-]?[0-9]+[.][0-9]*(?:[Ee][+-]?[0-9]+)?$/.test(exact))throw Error("ifc.layer-usage.number");const mantissa=exact.split(/[Ee]/)[0]!,negative=mantissa.startsWith("-"),zero=!/[1-9]/.test(mantissa);if(nonnegative&&negative&&!zero||positive&&(negative||zero))throw Error("ifc.layer-usage.number");return{value:exact,precision:"source"}}
 if(nonnegative&&(n<0||Object.is(n,-0))||positive&&n<=0)throw Error("ifc.layer-usage.number");return{value:Object.is(n,-0)?"-0":String(n),precision:"binary64"};
}
const optionalText=(v:IfcValue|undefined)=>v?.kind==="unset"?undefined:v?.kind==="string"&&v.value.length<=32767?v.value:(()=>{throw Error("ifc.layer-usage.text")})();
/** 📐 Retain project unit identity, author order and no mutation grant. */
export async function inspectLayerUsage(snapshot:IfcSnapshot,usage:IfcEntity,entities:ReadonlyMap<bigint,IfcEntity>,revision:string,current:()=>string,control:TypeMaterialControl,lookup?:MaterialTokenLookup){
 const source=snapshot.entities,length=source.length,check=()=>{control.signal.throwIfAborted();if(current()!==revision||snapshot.entities!==source||source.length!==length)throw Error("ifc.layer-usage.stale")};check();
 if(usage.name!=="IFCMATERIALLAYERSETUSAGE")throw Error("ifc.layer-usage.kind");
 const setId=ref(usage.args[slot(usage,"ForLayerSet","IFCMATERIALLAYERSET")]),set=setId===undefined?undefined:entities.get(setId);if(!set||set.name!=="IFCMATERIALLAYERSET")throw Error("ifc.layer-usage.set");
 const direction=usage.args[slot(usage,"LayerSetDirection","IFCLAYERSETDIRECTIONENUM")],sense=usage.args[slot(usage,"DirectionSense","IFCDIRECTIONSENSEENUM")];if(direction?.kind!=="enum"||!["AXIS1","AXIS2","AXIS3"].includes(direction.value)||sense?.kind!=="enum"||!["POSITIVE","NEGATIVE"].includes(sense.value))throw Error("ifc.layer-usage.direction");
 const offsetValue=usage.args[slot(usage,"OffsetFromReferenceLine","IFCLENGTHMEASURE")],offset=numeric(offsetValue,false,false,lookup?.(usage.id,"OffsetFromReferenceLine",offsetValue)),extentValue=usage.args[slot(usage,"ReferenceExtent","IFCPOSITIVELENGTHMEASURE")],extent=extentValue?.kind==="unset"?undefined:numeric(extentValue,false,true,lookup?.(usage.id,"ReferenceExtent",extentValue));
 const data=await inspectLayerSet(snapshot,set,entities,revision,current,control,lookup);check();return{id:usage.id,set:data.id,setName:data.setName,direction:direction.value as "AXIS1"|"AXIS2"|"AXIS3",sense:sense.value as "POSITIVE"|"NEGATIVE",offset:offset.value,offsetPrecision:offset.precision,extent:extent?.value,extentPrecision:extent?.precision,unit:data.unit,layers:data.layers};
}

/** 🧱 Inspect a source-owned layer set for either occurrence or type. */
export async function inspectLayerSet(snapshot:IfcSnapshot,set:IfcEntity,entities:ReadonlyMap<bigint,IfcEntity>,revision:string,current:()=>string,control:TypeMaterialControl,lookup?:MaterialTokenLookup){
 const source=snapshot.entities,length=source.length,check=()=>{control.signal.throwIfAborted();if(current()!==revision||snapshot.entities!==source||source.length!==length)throw Error("ifc.layer-usage.stale")};check();if(set.name!=="IFCMATERIALLAYERSET")throw Error("ifc.layer-usage.set");
 const members=set.args[slot(set,"MaterialLayers","IFCMATERIALLAYER",true)];if(members?.kind!=="aggregate"||members.value.length<1||members.value.length>256)throw Error("ifc.layer-usage.limit");
 let unit="unresolved";try{const result=await proveIfc4ProjectMeasureUnit(new Ifc4GeometryGraph(snapshot),"length",revision,current,control.signal,control.yieldControl,control.progress);const units:Record<number,string>={[-18]:"am",[-15]:"fm",[-12]:"pm",[-9]:"nm",[-6]:"µm",[-3]:"mm",[-2]:"cm",[-1]:"dm",0:"m",1:"dam",2:"hm",3:"km",6:"Mm",9:"Gm",12:"Tm",15:"Pm",18:"Em"};unit=units[result.scale10]??"unresolved"}catch(error){if(control.signal.aborted)throw error;if(!(error instanceof Error)||!["ifc.measure.unit","ifc.measure.project"].includes(error.message))throw error}
 const layers:{id:bigint;material:bigint;name:string;layerName?:string;thickness:string;precision:"source"|"binary64"}[]=[];
 for(const [index,item] of members.value.entries()){const id=ref(item),layer=id===undefined?undefined:entities.get(id);if(!layer||layer.name!=="IFCMATERIALLAYER")throw Error("ifc.layer-usage.layer");const materialId=ref(layer.args[slot(layer,"Material","IFCMATERIAL")]),material=materialId===undefined?undefined:entities.get(materialId);if(!material||material.name!=="IFCMATERIAL")throw Error("ifc.layer-usage.material");const name=material.args[slot(material,"Name","IFCLABEL")];if(name?.kind!=="string"||name.value.length>32767)throw Error("ifc.layer-usage.text");const value=layer.args[slot(layer,"LayerThickness","IFCNONNEGATIVELENGTHMEASURE")],thickness=numeric(value,true,false,lookup?.(layer.id,"LayerThickness",value)),layerName=optionalText(layer.args[slot(layer,"Name","IFCLABEL")]);layers.push({id:layer.id,material:material.id,name:name.value,layerName,thickness:thickness.value,precision:thickness.precision});if((index+1)%32===0){check();control.progress("layer-usage",index+1,members.value.length);await control.yieldControl();check()}}
 check();return{id:set.id,setName:optionalText(set.args[slot(set,"LayerSetName","IFCLABEL")]),unit,layers};
}
