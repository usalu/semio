import {isAbsolute,relative,resolve,sep} from "node:path";
import {isRetainedPlaygroundSourceCutV1,requireOwnedPlaygroundSourceCutControlV1,type PlaygroundSourceCutV1} from "../🟦️.ts";
import {cargoWorkspaceForManifest,parseCargoPreparationSelectionV1,prepareCargoOwnersControlledV1} from "../../../../🗂️workspaces/🦀️cargo/🟦️.ts";
import {cargoPhysicalObservationsHoldV1,type CargoPhysicalObservationV1,type CargoPhysicalObservationsV1} from "../../../../🗂️workspaces/🦀️cargo/🛠️preparation/👁️witness/🟦️.ts";
import type {CargoPreparationControlV1} from "../../../../🗂️workspaces/🦀️cargo/🛠️preparation/🎛️control/🟦️.ts";
import type {ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

declare const selectionBrand:unique symbol;
export type RetainedRecipeFreeSelectionV1=Readonly<{readonly [selectionBrand]:true}>;
type Selection=Readonly<{manifest:string;packages:readonly string[]}>;
type Owner=Readonly<{invocation:ScriptInvocation;cut:PlaygroundSourceCutV1;control:CargoPreparationControlV1;key:string;observations:readonly CargoPhysicalObservationV1[]}>;
const owners=new WeakMap<object,Owner>();
const key=(selections:readonly Selection[]):string=>JSON.stringify(selections.map(value=>parseCargoPreparationSelectionV1(value)));

/** 🪪️ Rechecks a live recipe-free selection against its exact cut, issuer and observed source facts. */
export function requireRetainedRecipeFreeSelectionV1(value:unknown,invocation:ScriptInvocation,cut:PlaygroundSourceCutV1,control:CargoPreparationControlV1,selections:readonly Selection[]):void{
 if(!value||typeof value!=="object")throw Error("Actual retained recipe-free selection required");const owner=owners.get(value);if(!owner||owner.invocation!==invocation||owner.cut!==cut||owner.control!==control||owner.key!==key(selections))throw Error("Exact retained recipe-free selection required");requireOwnedPlaygroundSourceCutControlV1(invocation,cut,control.leaseControl);if(!cargoPhysicalObservationsHoldV1(cut.sourceRoot,owner.observations))throw Error("Retained recipe-free source observations changed");
}

/** 🦀️ Holds a planner-issued recipe-free witness on the actual retained source; it does not authorize an overlay or Cargo execution. */
export async function withRetainedRecipeFreeSelectionV1<T>(invocation:ScriptInvocation,cut:PlaygroundSourceCutV1,control:CargoPreparationControlV1,selections:readonly Selection[],body:(witness:RetainedRecipeFreeSelectionV1)=>Promise<T>):Promise<T>{
 requireOwnedPlaygroundSourceCutControlV1(invocation,cut,control.leaseControl);if(!isRetainedPlaygroundSourceCutV1(invocation,cut)||control.signal!==control.leaseControl.signal||!Array.isArray(selections)||!selections.length||typeof body!=="function")throw Error("Actual retained Cargo selection required");const rows=selections.map(value=>parseCargoPreparationSelectionV1(value)),selectionKey=key(rows);if(new Set(rows.map(row=>JSON.stringify([row.manifest,[...row.packages].sort()]))).size!==rows.length)throw Error("Distinct retained Cargo selections required");const observations:CargoPhysicalObservationsV1=new Map();for(const row of rows){const scope=cargoWorkspaceForManifest(cut.sourceRoot,row.manifest,observations);const planned=await prepareCargoOwnersControlledV1(cut.sourceRoot,scope,control,row.packages,undefined,observations,()=>{throw Error("Retained selection requires a preparation recipe");});if(planned.ran||planned.recipes.length)throw Error("Retained selection requires a preparation recipe");}const witness=Object.freeze({}) as RetainedRecipeFreeSelectionV1;owners.set(witness,{invocation,cut,control,key:selectionKey,observations:Object.freeze([...observations.values()])});try{requireRetainedRecipeFreeSelectionV1(witness,invocation,cut,control,rows);const result=await body(witness);requireRetainedRecipeFreeSelectionV1(witness,invocation,cut,control,rows);return result;}finally{owners.delete(witness);}
}

/** 🪞️ Rechecks every planner-visible source fact against the exact copied overlay root. */
export function requireRetainedRecipeFreeSelectionCopyV1(value:unknown,invocation:ScriptInvocation,cut:PlaygroundSourceCutV1,control:CargoPreparationControlV1,selections:readonly Selection[],copy:string):void{
 requireRetainedRecipeFreeSelectionV1(value,invocation,cut,control,selections);const owner=owners.get(value as object)!,source=resolve(cut.sourceRoot),target=resolve(copy);if(source===target)throw Error("Separate retained selection copy required");const rows=owner.observations.map(row=>{const path=relative(source,row.path);if(path===".."||path.startsWith(".."+sep)||isAbsolute(path))throw Error("Observed selection path escaped source");return {operation:row.operation,path:resolve(target,path),stamp:row.stamp,...row.entries?{entries:row.entries}:{}};});if(!cargoPhysicalObservationsHoldV1(target,rows))throw Error("Retained selection copy observations changed");
}
