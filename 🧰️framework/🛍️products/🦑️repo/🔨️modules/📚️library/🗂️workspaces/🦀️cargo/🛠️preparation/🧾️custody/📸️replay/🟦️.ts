import {isAbsolute,join,relative,resolve,sep} from "node:path";
import {cargoPreparationInputV1,type CargoPreparationInputV1,type CargoPreparationObservationV1} from "../🟦️.ts";
import {recheckRetainedPlaygroundPreparationOverlayV1,type PlaygroundSourceCutV1,type PlaygroundSourceOverlayV1} from "../../../../../🎛️commands/🛠️dev/📸️cut/🟦️.ts";
import {readCheckoutSnapshotRowsV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "@semio-tech/process/leases";
import type {ScriptInvocation} from "@semio-tech/process/routing";

function local(root:string,path:string):string{
 const value=relative(root,path);if(!isAbsolute(path)||isAbsolute(value)||value===".."||value.startsWith(".."+sep)||value.split(sep).includes("node_modules"))throw Error("Retained recipe path outside overlay");return value;
}

/** 🧪️ Compares actual replay rows with physical overlay and held cut bytes without issuing custody. */
export function assertRetainedRecipeRowsV1(overlay:string,cut:string,rows:ReadonlyMap<string,string>,recipes:readonly CargoPreparationObservationV1[]):void{
 overlay=resolve(overlay);cut=resolve(cut);if(!Array.isArray(recipes))throw Error("Actual retained recipe rows required");
 for(const recipe of recipes){
  if(recipe.version!==1||recipe.root!==overlay||recipe.sourceRoot!==overlay||!Array.isArray(recipe.command)||!recipe.command.length||!Array.isArray(recipe.sources)||!recipe.sources.some((row:CargoPreparationInputV1)=>row.path===recipe.script)||!Array.isArray(recipe.resolutions))throw Error("Exact retained recipe execution required");
  const sourceSet=new Set(recipe.sources.map((row:CargoPreparationInputV1)=>row.path));
  for(const edge of recipe.resolutions){local(overlay,edge.source);local(overlay,edge.selected);if(!sourceSet.has(edge.source)||!sourceSet.has(edge.selected))throw Error("Retained recipe resolution lacks captured source");}
  for(const [stage,inputs] of [["source",recipe.sources],["resolver",recipe.resolverInputs],["input",recipe.inputs],["output",recipe.outputs]] as const){
   if(!Array.isArray(inputs))throw Error("Complete retained recipe custody required");
   for(const input of inputs){
    const path=local(overlay,input.path),cutPath=join(cut,path),actual=cargoPreparationInputV1(overlay,input.path,input.kind,input.suffix).sha256,expected=cargoPreparationInputV1(cut,cutPath,input.kind,input.suffix).sha256;
    if(actual!==input.sha256||expected!==input.sha256)throw Error("Retained recipe "+stage+" differs from held cut: "+path);
    if(input.kind==="file"&&input.sha256!==null&&rows.get(path.split(sep).join("/"))!==input.sha256)throw Error("Retained recipe file lacks exact snapshot row: "+path);
    if(stage==="output"&&(input.kind!=="file"||input.sha256===null))throw Error("Exact retained recipe output required");
   }
  }
 }
}

/** 🔏️ Rechecks actual recipe custody against the issued overlay and immutable captured source. */
export async function verifyRetainedCargoRecipeReplayV1(invocation:ScriptInvocation,cut:PlaygroundSourceCutV1,overlay:PlaygroundSourceOverlayV1,control:ResourceLeaseControl,recipes:readonly CargoPreparationObservationV1[]):Promise<void>{
 const facts=await recheckRetainedPlaygroundPreparationOverlayV1(invocation,cut,overlay,control);checkResourceLeaseControl(control);const rows=await readCheckoutSnapshotRowsV1(facts.sourceRoot);assertRetainedRecipeRowsV1(facts.overlayRoot,facts.sourceRoot,rows,recipes);checkResourceLeaseControl(control);await recheckRetainedPlaygroundPreparationOverlayV1(invocation,cut,overlay,control);
}
