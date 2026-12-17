import {isAbsolute,join,relative,resolve,sep} from "node:path";
import {admitCargoPreparationObservationV1,cargoPreparationImplementationOwnedV1,cargoPreparationInputV1,type CargoPreparationInputV1} from "../🟦️.ts";
import {cargoPhysicalObservationsHoldV1,type CargoPhysicalObservationV1} from "../../👁️witness/🟦️.ts";
import {concurrentEditV1,staleImplementationV1} from "../../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import policy from "./🧬️schema/🔣️.json" with {type:"json"};
import { refuseWorkspacesV1 } from "../../../../📖️texts/🟦️.ts";

/** 🧭️ Names the rejected preparation recipe, path and resolution stage. */
export class PreparationCutPathErrorV1 extends Error{
 readonly path:string;readonly recipe:string;readonly stage:string;
 constructor(path:string,recipe:string,stage:string,reason:string){
  const maximum=policy.definitions.Policy.const.maximumDiagnosticCharacters,short=(value:string)=>value.length>maximum?value.slice(0,maximum)+"…":value;
  const detail={path:short(path),recipe:short(recipe),stage:short(stage),reason:short(reason)};
  super("Unsupported external preparation path: "+JSON.stringify(detail));this.name="PreparationCutPathErrorV1";this.path=detail.path;this.recipe=detail.recipe;this.stage=detail.stage;
 }
}

/** 🧾️ Requires every held workspace manifest and configuration input to match the captured cut. */
export function assertCargoPreparationCutInputsV1(origin:string,cut:string,inputs:readonly CargoPreparationInputV1[]):void{
 if(!Array.isArray(inputs)||!inputs.length)throw refuseWorkspacesV1("invalid","cargo.held-cargo-preparation-inputs-required");origin=resolve(origin);cut=resolve(cut);
 for(const input of inputs){const local=relative(origin,input.path);if(!isAbsolute(input.path)||isAbsolute(local)||local===".."||local.startsWith(".."+sep)||local.split(sep).includes("node_modules")||input.kind!=="file"||input.suffix!==undefined)throw refuseWorkspacesV1("invalid","cargo.held-workspace-preparation-input-required");const actual=cargoPreparationInputV1(cut,join(cut,local),"file").sha256;if(actual!==input.sha256)throw concurrentEditV1("bytes",input.path,"Held Cargo preparation input differs from captured cut","build");}
}

/** 🗂️ Replays the held workspace discovery questions against the captured cut without live stat shortcuts. */
export function assertCargoPreparationCutObservationsV1(origin:string,cut:string,observations:readonly CargoPhysicalObservationV1[]):void{
 if(!Array.isArray(observations)||!observations.length)throw refuseWorkspacesV1("invalid","cargo.held-cargo-physical-observations-required");origin=resolve(origin);cut=resolve(cut);
 const projected=observations.map(row=>{const local=relative(origin,row.path);if(!isAbsolute(row.path)||isAbsolute(local)||local===".."||local.startsWith(".."+sep))throw refuseWorkspacesV1("invalid","cargo.held-workspace-observation-required");return{operation:row.operation,path:join(cut,local),stamp:row.stamp,...(row.entries?{entries:row.entries}:{})};});
 const failure:{detail?:Readonly<{operation:string;path:string;expected?:string;observed?:string}>}={};
 if(!cargoPhysicalObservationsHoldV1(cut,projected,detail=>{failure.detail=detail;})){const row=failure.detail,detail=row?JSON.stringify({...row,path:relative(cut,row.path).split(sep).join("/")||"."}).slice(0,policy.definitions.Policy.const.maximumDiagnosticCharacters):"unknown";throw concurrentEditV1("input",origin,"Held Cargo workspace discovery differs from captured cut: "+detail,"build");}
}

/** 🔍️ Compares tracked in-workspace recipe files to their captured cut; this check issues no authority. */
export function assertCargoPreparationCutBytesV1(origin:string,cut:string,values:readonly unknown[]):void{
 origin=resolve(origin);cut=resolve(cut);
 const map=(path:string,recipe:string,stage:string):string=>{
  const local=relative(origin,path);if(isAbsolute(local)||local===".."||local.startsWith(".."+sep))throw new PreparationCutPathErrorV1(path,recipe,stage,"outside workspace");
  if(local.split(sep).includes("node_modules"))throw new PreparationCutPathErrorV1(path,recipe,stage,"dependency generation is not in the captured cut");
  return join(cut,local);
 };
 for(const value of values){
  const row=admitCargoPreparationObservationV1(value);if(row.root!==origin)throw refuseWorkspacesV1("invalid","cargo.exact-preparation-origin-required");
  const sources=new Set(row.sources.map(input=>input.path));if(!sources.has(row.script))throw refuseWorkspacesV1("invalid","cargo.preparation-script-source-required");
  for(const edge of row.resolutions){map(edge.source,row.script,"resolution-source");map(edge.selected,row.script,"resolution-selected");if(!sources.has(edge.source)||!sources.has(edge.selected))throw refuseWorkspacesV1("invalid","cargo.unsupported-preparation-resolution");}
  for(const [stage,inputs]of [["source",row.sources],["resolver-input",row.resolverInputs],["input",row.inputs],["output",row.outputs]]as const)for(const input of inputs){
   if((stage==="source"||stage==="resolver-input")&&input.path!==row.script&&cargoPreparationImplementationOwnedV1(origin,input.path))continue;
   const captured=map(input.path,row.script,stage),maximum=policy.definitions.Policy.const.maximumDiagnosticCharacters;
   const short=(value:string)=>value.length>maximum?value.slice(0,maximum)+"…":value;
   const context=JSON.stringify({recipe:short(relative(origin,row.script)),path:short(relative(origin,input.path)),stage,kind:input.kind,expected:input.sha256===null?"absent":"sha256:"+input.sha256,...(input.suffix===undefined?{}:{suffix:input.suffix})});
   let actual:string|null;
   try{actual=cargoPreparationInputV1(cut,captured,input.kind,input.suffix).sha256;}catch(error){throw refuseWorkspacesV1("failed","cargo.preparation-cut-input-refused",{context:String(context)},{cause:error});}
   if(actual===input.sha256)continue;
   if(stage==="source"){
    let live:string|null|undefined;
    try{live=cargoPreparationInputV1(origin,input.path,input.kind,input.suffix).sha256;}catch{}
    if(live===actual)throw staleImplementationV1("Preparation bytes differ from captured cut: "+context);
   }
   throw concurrentEditV1("bytes",input.path,"Preparation bytes differ from captured cut: "+context,"build");
  }
 }
}
