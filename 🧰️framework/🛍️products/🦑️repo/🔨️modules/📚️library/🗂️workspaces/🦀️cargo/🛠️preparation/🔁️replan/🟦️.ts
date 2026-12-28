import schema from"./🧬️schema/🔣️.json" with { type: "json" };
/** 🧭️ Bounds semantic manifest replanning until the synchronization receipt is published; update and locked fetch converge on the current manifests. */
export const cargoPreparationReplanPolicyV1=schema.definitions.Policy.const;
/** 🔄️ Distinguishes a current manifest or member roster from permanent custody failures. */
export class CargoPreparationManifestChangedV1 extends Error{}

/** 🔐️ Restarts preparation if the locked fetch observed a different lock. */
export function assertCargoPreparedLockV1(path:string,before:string,after:string|null):void{if(before!==after)throw new CargoPreparationManifestChangedV1(`Prepared lock changed: ${path}`);}

import {relative,sep} from "node:path";
import {cargoPhysicalObservationsHoldV1,type CargoPhysicalObservationV1} from "../👁️witness/🟦️.ts";
/** 🔎️ Refuses a changed physical member observation with its bounded identity for diagnosis. */
export function assertPreparedCargoObservationsV1(root:string,observations:readonly CargoPhysicalObservationV1[]):void{const captured:{detail?:Readonly<{operation:string;path:string;expected?:string;observed?:string}>}={};if(!cargoPhysicalObservationsHoldV1(root,observations,detail=>{captured.detail=detail;})){const failure=captured.detail,detail=failure?JSON.stringify({...failure,path:relative(root,failure.path).split(sep).join("/")||"."}).slice(0,512):"unknown";throw new CargoPreparationManifestChangedV1("Prepared member roster changed: "+detail);}}
