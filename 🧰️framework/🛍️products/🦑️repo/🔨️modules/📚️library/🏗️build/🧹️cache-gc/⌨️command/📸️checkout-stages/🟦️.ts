import {isAbsolute} from "node:path";
import type {snapshotBackingKindV1} from "../../../📸️snapshot/🪨️lane-store/🟦️.ts";
import recoverySchema from "../../../🌡️host-capacity/🧹️disk-recovery/🧬️schema/🔣️.json" with {type:"json"};

type BackingOptionsV1=NonNullable<Parameters<typeof snapshotBackingKindV1>[2]>&Readonly<{signal?:AbortSignal;progress?:()=>void|Promise<void>}>;

/** 🧭️ Collects checkout staging only for an explicitly selected source-snapshots write on the pressure backing issued by the host Warden. */
export async function collectCheckoutStagesV1(workspace:string,environment:Readonly<Record<string,string|undefined>>,selection:Readonly<{dryRun:boolean;only?:ReadonlySet<string>|undefined}>,options:BackingOptionsV1={}):Promise<readonly string[]>{
 const backing=environment[recoverySchema.definitions.CheckoutStageReclaim.const.backingEnvironment];
 if(selection.dryRun||selection.only?.has("source-snapshots")!==true||environment[recoverySchema.definitions.Policy.const.environmentChild]!=="1"||!backing||!isAbsolute(backing))return [];
 options.signal?.throwIfAborted();
 await options.progress?.();
 options.signal?.throwIfAborted();
 const [{pruneAbandonedCheckoutStagesV1},{snapshotBackingKindV1}]=await Promise.all([
  import("../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts"),
  import("../../../📸️snapshot/🪨️lane-store/🟦️.ts"),
 ]);
 const custody=options.device===undefined?{}:{device:options.device};
 return pruneAbandonedCheckoutStagesV1(environment.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT??workspace,environment,
  base=>snapshotBackingKindV1(base,backing,custody)!==undefined,options.signal);
}
