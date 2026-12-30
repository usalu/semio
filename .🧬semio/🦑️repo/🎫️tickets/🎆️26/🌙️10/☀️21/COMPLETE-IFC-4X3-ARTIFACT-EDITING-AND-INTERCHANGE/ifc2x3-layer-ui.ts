/** 🧱 Route IFC2X3 layer usage through a distinct read-only worker response. */
import {resolve} from "node:path";
import {readFileSync} from "node:fs";
import {layerUsageUpdates} from "./ifc4-layer-usage-ui.ts";
import {layer2OwnerUpdates} from "./ifc2x3-layer-owner-overlay.ts";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const one=(source:string,anchor:string,replacement:string)=>{if(source.split(anchor).length!==2)throw Error("IFC2X3 layer UI anchor "+anchor);return source.replace(anchor,()=>replacement)};
export function layer2Updates(){
 const updates=layerUsageUpdates();for(const [path,source] of layer2OwnerUpdates())updates.set(path,source);
 const editionPath=resolve(root,"edition.ts"),workerPath=resolve(root,"edition-worker.ts"),appPath=resolve(root,"app.ts");let edition=updates.get(editionPath)!,worker=updates.get(workerPath)??readFileSync(workerPath,"utf8"),app=updates.get(appPath)!;
 edition=layer2Edition(edition);worker=layer2Worker(worker);app=layer2App(app);updates.set(editionPath,edition);updates.set(workerPath,worker);updates.set(appPath,app);return updates;
}

export function layer2Edition(edition:string){
 edition=one(edition,'  | {kind:"material-inspection";','  | {kind:"layer2-inspection";revision:string;product:bigint;requestId:string}\n  | {kind:"material-inspection";');
 edition=one(edition,'  | {kind:"material-eligibility";','  | {kind:"layer-usage";revision:string;requestId:string;product:bigint;relation:bigint;affected:number;usage:EditionLayerUsage}\n  | {kind:"material-eligibility";');
 const validator=`function validLayer2(value:unknown):value is EditionLayerUsage{
 if(!value||typeof value!=="object")return false;const v=value as EditionLayerUsage,id=(x:unknown)=>typeof x==="bigint"&&x>0n&&x<=18446744073709551615n,text=(x:unknown)=>typeof x==="string"&&x.length<=32767,decimal=(x:unknown,positive=false)=>{if(typeof x!=="string"||x.length>4115||!/^[-]?[0-9]+(?:[.][0-9]+)?(?:e[-]?[0-9]+)?$/iu.test(x))return false;const mantissa=x.split(/[eE]/)[0]!;return !positive||!mantissa.startsWith("-")&&/[1-9]/.test(mantissa)};
 if(!id(v.id)||!id(v.set)||(v.setName!==undefined&&!text(v.setName))||!["AXIS1","AXIS2","AXIS3"].includes(v.direction)||!["POSITIVE","NEGATIVE"].includes(v.sense)||!decimal(v.offset)||v.extent!==undefined||!["unresolved","am","fm","pm","nm","µm","mm","cm","dm","m","dam","hm","km","Mm","Gm","Tm","Pm","Em"].includes(v.unit)||!Array.isArray(v.layers)||v.layers.length<1||v.layers.length>256)return false;
 return v.layers.every(layer=>!!layer&&typeof layer==="object"&&id(layer.id)&&id(layer.material)&&text(layer.name)&&layer.layerName===undefined&&decimal(layer.thickness,true));
}\n`;
 edition=one(edition,'export type EditionPreview = ',validator+'export type EditionPreview = ');
 const method='  inspectLayer2(product:bigint,requestId:string,control:IfcIoControl){if(this.#edition!=="IFC2X3"||!requestId||requestId.length>128||typeof product!=="bigint"||product<=0n)return Promise.reject(Error("ifc.layer2.input"));return this.#ordered(control,async owned=>{await this.#resume(owned);const revision=this.#state!.revision,response=await this.#request({kind:"layer2-inspection",revision,product,requestId},owned);owned.signal?.throwIfAborted();if(response.kind!=="layer-usage"||response.revision!==revision||response.requestId!==requestId||response.product!==product||typeof response.relation!=="bigint"||response.relation<=0n||response.relation>18446744073709551615n||!Number.isSafeInteger(response.affected)||response.affected<1||response.affected>4096||!validLayer2(response.usage))throw Error("ifc.layer2.stale");return response})}\n';
 edition=one(edition,'  inspectPrivateMaterial(product:',method+'  inspectPrivateMaterial(product:');
 return edition;
}
export function layer2Worker(worker:string){
 worker=one(worker,'    inspectPrivateMaterial?(revision:string,','    inspectLayerUsage?(revision:string,product:bigint,requestId:string,progress:(phase:string,work:number,limit:number)=>void):Promise<Extract<EditionMessage,{kind:"layer-usage"}>>;\n    inspectPrivateMaterial?(revision:string,');
 worker=one(worker,'    } else if (data.kind === "material-inspection") {','    } else if (data.kind === "layer2-inspection") {\n      if(!editor.owner.inspectLayerUsage||typeof data.requestId!=="string"||!data.requestId||data.requestId.length>128)throw Error("ifc.layer2.input");worker.postMessage(await editor.owner.inspectLayerUsage(data.revision,data.product,data.requestId,progress));\n    } else if (data.kind === "material-inspection") {');
 return worker;
}
export function layer2App(app:string){
 const before='materials.publish(key,{assignments:[],diagnostics:[locale==="de"?"Das Material ist gemeinsam verwendet oder für diese Bearbeitung nicht verfügbar.":"The material is shared or unavailable for this edit."]})';
 const after='try{const result=await source.session.inspectLayer2(selected.id,token,control);control.signal.throwIfAborted();const layer=result.usage,material={id:layer.id,className:"IFCMATERIALLAYERSETUSAGE",name:layer.setName,attributes:[{name:"LAYERSETDIRECTION",value:layer.direction},{name:"DIRECTIONSENSE",value:layer.sense},{name:"OFFSETFROMLINE",value:layer.offset,unit:layer.unit}],children:[{id:layer.set,className:"IFCMATERIALLAYERSET",name:layer.setName,attributes:[],children:layer.layers.map(item=>({id:item.id,className:"IFCMATERIALLAYER",name:item.name,attributes:[{name:"LAYERTHICKNESS",value:item.thickness,unit:layer.unit}],children:[{id:item.material,className:"IFCMATERIAL",name:item.name,attributes:[],children:[]}]}))}]};materials.publish(key,{assignments:[{scope:"occurrence",relationId:result.relation,material}],diagnostics:[],directReadOnly:{affected:result.affected}})}catch(layerError){if(control.signal.aborted)throw layerError;if(!(layerError instanceof Error)||!layerError.message.startsWith("ifc.layer2."))throw layerError;materials.publish(key,{assignments:[],diagnostics:[locale==="de"?"Das Material ist gemeinsam verwendet oder für diese Bearbeitung nicht verfügbar.":"The material is shared or unavailable for this edit."]})}';
 app=one(app,before,after);
 return app;
}

/** 🔒 Build only IFC2X3 worker changes on an explicitly supplied IFC4-layer edition source. */
export function layer2NonAppUpdates(editionSource:string){
 const updates=layer2OwnerUpdates(),editionPath=resolve(root,"edition.ts"),workerPath=resolve(root,"edition-worker.ts");
 updates.set(editionPath,layer2Edition(editionSource));updates.set(workerPath,layer2Worker(readFileSync(workerPath,"utf8")));return updates;
}
