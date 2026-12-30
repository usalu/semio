/** 🧱 Present source-owned IFC4 layer usage without authoring controls. */
import {resolve} from "node:path";
import {existsSync,readFileSync} from "node:fs";
import {directOccurrenceMaterialUpdates} from "./ifc4-direct-occurrence-material-ui.ts";
import {layerUsageOwnerUpdates} from "./ifc4-layer-usage-owner-overlay.ts";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype"),io=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io");
const one=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("layer usage UI anchor "+a);return s.replace(a,()=>b)};
export function layerUsageUpdates(includeApp=true){
 const editionPath=resolve(root,"edition.ts"),appPath=resolve(root,"app.ts"),installed=existsSync(resolve(io,"occurrence-material-proof.ts")),updates=installed?new Map([[editionPath,readFileSync(editionPath,"utf8")],...(includeApp?[[appPath,readFileSync(appPath,"utf8")] as [string,string]]:[])] ):directOccurrenceMaterialUpdates(),owned=layerUsageOwnerUpdates();let edition=updates.get(editionPath)!;
 for(const name of ["occurrence-material-proof.ts","layer-usage-proof.ts"]){const path=resolve(io,name),value=owned.get(path);if(value===undefined)throw Error("layer usage owner missing "+name);updates.set(path,value)}
 const type=`export type EditionLayerUsage={id:bigint;set:bigint;setName?:string;direction:"AXIS1"|"AXIS2"|"AXIS3";sense:"POSITIVE"|"NEGATIVE";offset:string;extent?:string;unit:string;layers:{id:bigint;material:bigint;name:string;layerName?:string;thickness:string}[]};
function validLayerUsage(value:unknown,material:bigint):value is EditionLayerUsage{
 if(!value||typeof value!=="object")return false;const v=value as EditionLayerUsage,id=(x:unknown)=>typeof x==="bigint"&&x>0n&&x<=18446744073709551615n,text=(x:unknown)=>typeof x==="string"&&x.length<=32767,number=(x:unknown)=>typeof x==="string"&&x.length<=32&&/^-?(?:[0-9]+(?:\\.[0-9]*)?|\\.[0-9]+)(?:e[+-]?[0-9]+)?$/iu.test(x)&&Number.isFinite(Number(x));
 if(v.id!==material||!id(v.id)||!id(v.set)||(v.setName!==undefined&&!text(v.setName))||!["AXIS1","AXIS2","AXIS3"].includes(v.direction)||!["POSITIVE","NEGATIVE"].includes(v.sense)||!number(v.offset)||(v.extent!==undefined&&(!number(v.extent)||Number(v.extent)<=0))||!["unresolved","am","fm","pm","nm","µm","mm","cm","dm","m","dam","hm","km","Mm","Gm","Tm","Pm","Em"].includes(v.unit)||!Array.isArray(v.layers)||v.layers.length<1||v.layers.length>256)return false;
 return v.layers.every(layer=>!!layer&&typeof layer==="object"&&id(layer.id)&&id(layer.material)&&text(layer.name)&&(layer.layerName===undefined||text(layer.layerName))&&number(layer.thickness)&&Number(layer.thickness)>=0);
}
`;
 edition=one(edition,'export type EditionPreview = ',type+'export type EditionPreview = ');
 edition=one(edition,'scope:"occurrence";occurrence:bigint;relation:bigint;material:bigint;value:string;affected:number}','scope:"occurrence";occurrence:bigint;relation:bigint;material:bigint;value:string;affected:number;layerUsage?:EditionLayerUsage}');
 edition=one(edition,'if(!Number.isSafeInteger(response.affected)||response.affected<1)throw Error("ifc.occurrence-material.stale")','if(!Number.isSafeInteger(response.affected)||response.affected<1||(response.layerUsage!==undefined&&!validLayerUsage(response.layerUsage,response.material)))throw Error("ifc.occurrence-material.stale")');
 if(includeApp)updates.set(appPath,layerUsageApp(updates.get(appPath)!));else updates.delete(appPath);
 updates.set(editionPath,edition);return updates;
}

export function layerUsageApp(app:string){
 const before='const material={id:result.material,className:"IFCMATERIAL",name:result.value,attributes:[],children:[]};if(result.scope==="occurrence")materials.publish(key,{assignments:[{scope:"occurrence",relationId:result.relation,material}],diagnostics:[],directReadOnly:{affected:result.affected}});else materials.publish(key,{assignments:[{scope:"type",relationId:result.relation,typeId:result.type,typeRelationId:result.typeRelation,material}],diagnostics:[],sharedReadOnly:!result.editable,inherited:{type:result.type,typeRelation:result.typeRelation}})';
 const after='const layer=result.scope==="occurrence"?result.layerUsage:undefined,material=layer?{id:layer.id,className:"IFCMATERIALLAYERSETUSAGE",name:layer.setName,attributes:[{name:"LAYERSETDIRECTION",value:layer.direction},{name:"DIRECTIONSENSE",value:layer.sense},{name:"OFFSETFROMLINE",value:layer.offset,unit:layer.unit},...(layer.extent===undefined?[]:[{name:"REFERENCEEXTENT",value:layer.extent,unit:layer.unit}])],children:[{id:layer.set,className:"IFCMATERIALLAYERSET",name:layer.setName,attributes:[],children:layer.layers.map(item=>({id:item.id,className:"IFCMATERIALLAYER",name:item.layerName??item.name,attributes:[{name:"LAYERTHICKNESS",value:item.thickness,unit:layer.unit}],children:[{id:item.material,className:"IFCMATERIAL",name:item.name,attributes:[],children:[]}]}))}]}:{id:result.material,className:"IFCMATERIAL",name:result.value,attributes:[],children:[]};if(result.scope==="occurrence")materials.publish(key,{assignments:[{scope:"occurrence",relationId:result.relation,material}],diagnostics:[],directReadOnly:{affected:result.affected}});else materials.publish(key,{assignments:[{scope:"type",relationId:result.relation,typeId:result.type,typeRelationId:result.typeRelation,material}],diagnostics:[],sharedReadOnly:!result.editable,inherited:{type:result.type,typeRelation:result.typeRelation}})';
 app=one(app,before,after);
 app=one(app,'!error.message.startsWith("ifc.occurrence-material.")&&!error.message.startsWith("ifc.inherited-material.")','!error.message.startsWith("ifc.layer-usage.")&&!error.message.startsWith("ifc.occurrence-material.")&&!error.message.startsWith("ifc.inherited-material.")');
 return app;
}
