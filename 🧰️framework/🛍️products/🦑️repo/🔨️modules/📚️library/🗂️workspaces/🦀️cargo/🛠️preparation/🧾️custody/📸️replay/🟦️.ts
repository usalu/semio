import {lstat} from "node:fs/promises";
import {isAbsolute,join,relative,resolve,sep} from "node:path";
import {cargoPreparationInputV1,requireRetainedPlaygroundPreparationOverlayV1,recheckRetainedPlaygroundPreparationOverlayV1,type CargoPreparationInputV1,type CargoPreparationObservationV1} from "../🟦️.ts";
import type {PlaygroundSourceCutV1,PlaygroundSourceOverlayV1} from "../../../../../🎛️commands/🛠️dev/📸️cut/🟦️.ts";
import {readCheckoutSnapshotRowsV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import type {ScriptInvocation} from "@semio-tech/process/routing";
import { refuseWorkspacesV1 } from "../../../../📖️texts/🟦️.ts";

function local(root:string,path:string):string{
 const value=relative(root,path);if(!isAbsolute(path)||isAbsolute(value)||value===".."||value.startsWith(".."+sep)||value.split(sep).includes("node_modules"))throw refuseWorkspacesV1("invalid","cargo.retained-recipe-path-outside-overlay");return value;
}

/** 🧪️ Compares actual replay rows with physical overlay and held cut bytes without issuing custody. */
export function assertRetainedRecipeRowsV1(overlay:string,cut:string,rows:ReadonlyMap<string,string>,recipes:readonly CargoPreparationObservationV1[]):void{
 overlay=resolve(overlay);cut=resolve(cut);if(!Array.isArray(recipes))throw refuseWorkspacesV1("invalid","cargo.actual-retained-recipe-rows-required");
 for(const recipe of recipes){
  if(recipe.version!==1||recipe.root!==overlay||recipe.sourceRoot!==overlay||!Array.isArray(recipe.command)||!recipe.command.length||!Array.isArray(recipe.sources)||!recipe.sources.some((row:CargoPreparationInputV1)=>row.path===recipe.script)||!Array.isArray(recipe.resolutions))throw refuseWorkspacesV1("invalid","cargo.exact-retained-recipe-execution-required");
  const sourceSet=new Set(recipe.sources.map((row:CargoPreparationInputV1)=>row.path));
  for(const edge of recipe.resolutions){local(overlay,edge.source);local(overlay,edge.selected);if(!sourceSet.has(edge.source)||!sourceSet.has(edge.selected))throw refuseWorkspacesV1("failed","cargo.retained-recipe-resolution-lacks-captured-source");}
  for(const [stage,inputs] of [["source",recipe.sources],["resolver",recipe.resolverInputs],["input",recipe.inputs],["output",recipe.outputs]] as const){
   if(!Array.isArray(inputs))throw refuseWorkspacesV1("invalid","cargo.complete-retained-recipe-custody-required");
   for(const input of inputs){
    const path=local(overlay,input.path),cutPath=join(cut,path),actual=cargoPreparationInputV1(overlay,input.path,input.kind,input.suffix).sha256,expected=cargoPreparationInputV1(cut,cutPath,input.kind,input.suffix).sha256;
    if(actual!==input.sha256||expected!==input.sha256)throw refuseWorkspacesV1("invalid","cargo.retained-recipe-differs-from-held-cut",{stage:String(stage),path:String(path)});
    if(input.kind==="file"&&input.sha256!==null&&rows.get(path.split(sep).join("/"))!==input.sha256)throw refuseWorkspacesV1("failed","cargo.retained-recipe-file-lacks-exact-snapshot-row",{path:String(path)});
    if(stage==="output"&&(input.kind!=="file"||input.sha256===null))throw refuseWorkspacesV1("invalid","cargo.exact-retained-recipe-output-required");
   }
  }
 }
}

type RetainedRecipeRowsV1=Readonly<{rows:ReadonlyMap<string,string>;sourceRoot:string;overlayRoot:string;sourceDev:bigint;sourceIno:bigint;overlayDev:bigint;overlayIno:bigint}>;
const retainedRecipeRowsV1=new WeakMap<PlaygroundSourceOverlayV1,Promise<RetainedRecipeRowsV1>>();
/** 🧹️ Drops the optional row index; a later proof authenticates and reads it again. */
export function releaseRetainedCargoRecipeReplayV1(overlay:PlaygroundSourceOverlayV1):void{retainedRecipeRowsV1.delete(overlay);}
/** 🔏️ Rechecks actual recipe custody against the issued overlay and immutable captured source. */
export async function verifyRetainedCargoRecipeReplayV1(invocation:ScriptInvocation,cut:PlaygroundSourceCutV1,overlay:PlaygroundSourceOverlayV1,control:ResourceLeaseControl,recipes:readonly CargoPreparationObservationV1[]):Promise<void>{
 const facts=requireRetainedPlaygroundPreparationOverlayV1(invocation,cut,overlay,control);checkResourceLeaseControl(control);let pending=retainedRecipeRowsV1.get(overlay);
 if(!pending){pending=(async()=>{const[beforeSource,beforeHeld]=await Promise.all([lstat(facts.sourceRoot,{bigint:true}),lstat(facts.overlayRoot,{bigint:true})]);await recheckRetainedPlaygroundPreparationOverlayV1(invocation,cut,overlay,control);const rows=await readCheckoutSnapshotRowsV1(facts.sourceRoot);await recheckRetainedPlaygroundPreparationOverlayV1(invocation,cut,overlay,control);const[source,held]=await Promise.all([lstat(facts.sourceRoot,{bigint:true}),lstat(facts.overlayRoot,{bigint:true})]);if(!source.isDirectory()||source.isSymbolicLink()||source.dev!==beforeSource.dev||source.ino!==beforeSource.ino||!held.isDirectory()||held.isSymbolicLink()||held.dev!==beforeHeld.dev||held.ino!==beforeHeld.ino)throw refuseWorkspacesV1("invalid","cargo.physical-retained-recipe-roots-required");return Object.freeze({rows,sourceRoot:facts.sourceRoot,overlayRoot:facts.overlayRoot,sourceDev:source.dev,sourceIno:source.ino,overlayDev:held.dev,overlayIno:held.ino});})();retainedRecipeRowsV1.set(overlay,pending);}
 let proof:RetainedRecipeRowsV1;try{proof=await pending;}catch(error){if(retainedRecipeRowsV1.get(overlay)===pending)retainedRecipeRowsV1.delete(overlay);throw error;}
 const check=async()=>{const current=requireRetainedPlaygroundPreparationOverlayV1(invocation,cut,overlay,control);checkResourceLeaseControl(control);if(current.sourceRoot!==proof.sourceRoot||current.overlayRoot!==proof.overlayRoot)throw refuseWorkspacesV1("failed","cargo.retained-recipe-roots-changed");const[source,held]=await Promise.all([lstat(current.sourceRoot,{bigint:true}),lstat(current.overlayRoot,{bigint:true})]);if(!source.isDirectory()||source.isSymbolicLink()||source.dev!==proof.sourceDev||source.ino!==proof.sourceIno||!held.isDirectory()||held.isSymbolicLink()||held.dev!==proof.overlayDev||held.ino!==proof.overlayIno)throw refuseWorkspacesV1("failed","cargo.retained-recipe-root-identity-changed");checkResourceLeaseControl(control);};
 await check();assertRetainedRecipeRowsV1(proof.overlayRoot,proof.sourceRoot,proof.rows,recipes);await check();
}
