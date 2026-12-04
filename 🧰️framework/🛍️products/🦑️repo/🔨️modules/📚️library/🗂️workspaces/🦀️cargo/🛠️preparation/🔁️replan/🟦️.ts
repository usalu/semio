import schema from"./🧬️schema/🔣️.json" with { type: "json" };
/** 🧭️ Bounds semantic manifest replanning until the synchronization receipt is published; update and locked fetch converge on the current manifests. */
export const cargoPreparationReplanPolicyV1=schema.definitions.Policy.const;
/** 🔄️ Distinguishes a current manifest or member roster from permanent custody failures. */
export class CargoPreparationManifestChangedV1 extends Error{}

/** 🔐️ Restarts preparation if the locked fetch observed a different lock. */
export function assertCargoPreparedLockV1(path:string,before:string,after:string|null):void{if(before!==after)throw new CargoPreparationManifestChangedV1(`Prepared lock changed: ${path}`);}
