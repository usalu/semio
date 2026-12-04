import {isAbsolute,join,relative,resolve,sep} from "node:path";
import {admitCargoPreparationObservationV1,cargoPreparationInputV1} from "../🟦️.ts";
import {concurrentEditV1,staleImplementationV1} from "../../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import policy from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🧭️ Names the rejected preparation recipe, path and resolution stage. */
export class PreparationCutPathErrorV1 extends Error{
 readonly path:string;readonly recipe:string;readonly stage:string;
 constructor(path:string,recipe:string,stage:string,reason:string){
  const maximum=policy.definitions.Policy.const.maximumDiagnosticCharacters,short=(value:string)=>value.length>maximum?value.slice(0,maximum)+"…":value;
  const detail={path:short(path),recipe:short(recipe),stage:short(stage),reason:short(reason)};
  super("Unsupported external preparation path: "+JSON.stringify(detail));this.name="PreparationCutPathErrorV1";this.path=detail.path;this.recipe=detail.recipe;this.stage=detail.stage;
 }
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
  const row=admitCargoPreparationObservationV1(value);if(row.root!==origin)throw Error("Exact preparation origin required");
  const sources=new Set(row.sources.map(input=>input.path));if(!sources.has(row.script))throw Error("Preparation script source required");
  for(const edge of row.resolutions){map(edge.source,row.script,"resolution-source");map(edge.selected,row.script,"resolution-selected");if(!sources.has(edge.source)||!sources.has(edge.selected))throw Error("Unsupported preparation resolution");}
  for(const [stage,inputs]of [["source",row.sources],["resolver-input",row.resolverInputs],["input",row.inputs],["output",row.outputs]]as const)for(const input of inputs){
   const captured=map(input.path,row.script,stage),maximum=policy.definitions.Policy.const.maximumDiagnosticCharacters;
   const short=(value:string)=>value.length>maximum?value.slice(0,maximum)+"…":value;
   const context=JSON.stringify({recipe:short(relative(origin,row.script)),path:short(relative(origin,input.path)),stage,kind:input.kind,expected:input.sha256===null?"absent":"sha256:"+input.sha256,...(input.suffix===undefined?{}:{suffix:input.suffix})});
   let actual:string|null;
   try{actual=cargoPreparationInputV1(cut,captured,input.kind,input.suffix).sha256;}catch(error){throw new Error("Preparation cut input refused: "+context,{cause:error});}
   if(actual===input.sha256)continue;
   const detail="Preparation bytes differ from captured cut: "+context;
   if(stage==="source"){
    let live:string|null|undefined;
    try{live=cargoPreparationInputV1(origin,input.path,input.kind,input.suffix).sha256;}catch{}
    if(live===actual)throw staleImplementationV1(detail);
   }
   throw concurrentEditV1("bytes",input.path,detail,"build");
  }
 }
}
