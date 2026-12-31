/** 🧮 Preserve exact IFC4 material decimal provenance through the inspector. */
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {materialCaptureOwnerUpdates} from "./ifc4-material-capture-overlay.ts";
const one=(source:string,anchor:string,replacement:string)=>{if(source.split(anchor).length!==2)throw Error("material capture UI anchor "+anchor);return source.replace(anchor,()=>replacement)};
export function materialCaptureEdition(source:string){
 source=one(source,'offset:string;extent?:string;unit:string;layers:{id:bigint;material:bigint;name:string;layerName?:string;thickness:string}[]','offset:string;offsetPrecision?:"source"|"binary64";extent?:string;extentPrecision?:"source"|"binary64";unit:string;layers:{id:bigint;material:bigint;name:string;layerName?:string;thickness:string;precision?:"source"|"binary64"}[]');
 const anchor='function validLayerUsage(value:unknown,material:bigint):value is EditionLayerUsage{';
 const helper=`function materialDecimal(value:unknown,precision:unknown,domain:"signed"|"nonnegative"|"positive"):boolean{
 if(typeof value!=="string"||value.length>4096||!Number.isFinite(Number(value)))return false;
 if(precision==="source"){
  if(!/^[+-]?[0-9]+[.][0-9]*(?:[Ee][+-]?[0-9]+)?$/.test(value))return false;
  const mantissa=value.split(/[Ee]/)[0]!,negative=mantissa.startsWith("-"),zero=!/[1-9]/.test(mantissa);
  return domain==="signed"||domain==="nonnegative"&&(!negative||zero)||domain==="positive"&&!negative&&!zero;
 }
 if(precision!==undefined&&precision!=="binary64"||value.length>32)return false;
 const n=Number(value);if(value!==String(n)&&!(value==="-0"&&Object.is(n,-0)))return false;
 return domain==="signed"||domain==="nonnegative"&&n>=0&&!Object.is(n,-0)||domain==="positive"&&n>0;
}
`;
 source=one(source,anchor,helper+anchor);
 source=one(source,'!number(v.offset)||(v.extent!==undefined&&(!number(v.extent)||Number(v.extent)<=0))','!materialDecimal(v.offset,v.offsetPrecision,"signed")||(v.extent===undefined?v.extentPrecision!==undefined:!materialDecimal(v.extent,v.extentPrecision,"positive"))');
 const old='number(layer.thickness)&&Number(layer.thickness)>=0&&!Object.is(Number(layer.thickness),-0)&&String(Number(layer.thickness))===layer.thickness';
 if(source.split(old).length!==3)throw Error("material capture thickness validators");
 return source.split(old).join('materialDecimal(layer.thickness,layer.precision,"nonnegative")');
}
export function materialCaptureInspector(source:string){return one(source,'export type IfcMaterialAttribute = { name: string; value: string; unit?: string };','export type IfcMaterialAttribute = { name: string; value: string; unit?: string; precision?: "source" | "binary64" };')}
export function materialCapturePanel(source:string){return one(source,'value.textContent = field.value + (field.unit ? " " + (field.unit === "unresolved" ? text.unresolved : field.unit) : "");','value.textContent = field.value + (field.unit ? " " + (field.unit === "unresolved" ? text.unresolved : field.unit) : "") + (field.precision ? " · " + (field.precision === "source" ? (context.language === "de" ? "Quelldezimalzahl" : "Source decimal") : (context.language === "de" ? "Binär64-Näherung" : "Binary64 approximation")) : "");')}
export function materialCaptureApp(source:string){
 source=one(source,'{name:"OFFSETFROMLINE",value:layer.offset,unit:layer.unit},...(layer.extent===undefined?[]:[{name:"REFERENCEEXTENT",value:layer.extent,unit:layer.unit}])','{name:"OFFSETFROMLINE",value:layer.offset,unit:layer.unit,precision:layer.offsetPrecision},...(layer.extent===undefined?[]:[{name:"REFERENCEEXTENT",value:layer.extent,unit:layer.unit,precision:layer.extentPrecision}])');
 source=one(source,'name:item.layerName??item.name,attributes:[{name:"LAYERTHICKNESS",value:item.thickness,unit:layer.unit}]','name:item.layerName??item.name,attributes:[{name:"LAYERTHICKNESS",value:item.thickness,unit:layer.unit,precision:item.precision}]');
 return one(source,'{name:"LAYERTHICKNESS",value:item.thickness,unit:set.unit}','{name:"LAYERTHICKNESS",value:item.thickness,unit:set.unit,precision:item.precision}');
}
export function materialCaptureUpdates(){const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype"),updates=materialCaptureOwnerUpdates();for(const [file,fn] of [["edition.ts",materialCaptureEdition],["material-inspector.ts",materialCaptureInspector],["material-panel.ts",materialCapturePanel],["app.ts",materialCaptureApp]] as const){const path=resolve(root,file);updates.set(path,fn(readFileSync(path,"utf8")))}return updates}
