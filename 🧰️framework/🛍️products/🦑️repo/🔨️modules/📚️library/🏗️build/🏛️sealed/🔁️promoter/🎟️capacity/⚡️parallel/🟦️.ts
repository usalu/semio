import {hostFloorMegabytesV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import {hostProfileV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🪞️profile/🟦️.ts";
import {hostAvailableOrFreeBytesV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts";
import {BUILD_HOST_CAPACITY_POLICY_V1} from "../../../../🌡️host-capacity/🎛️control/🟦️.ts";
import type {SealedPolicyV1} from "../../../🟦️.ts";

type FactsV1 = Readonly<{cores:number; spareMegabytes:number}>;

/** ⚡️ Bounds capture fan-out by CPU and memory above the host floor. */
export function stageParallelV1(policy:SealedPolicyV1, facts:FactsV1):number {
 const {stageParallel,stageMegabytes,stageCoreShare}=policy.promotion.verify;
 return Math.max(1,Math.min(stageParallel,Math.floor(facts.cores/stageCoreShare),Math.floor(facts.spareMegabytes/stageMegabytes)));
}

/** 🌡️ Samples the host before staging each batch of implementation captures. */
export function stageParallelOnHostV1(policy:SealedPolicyV1, environment:NodeJS.ProcessEnv):number {
 if(environment.SEMIO_HOST_CAPACITY_GRANT!==undefined)return 1;
 const host=hostProfileV1(environment),floor=hostFloorMegabytesV1(BUILD_HOST_CAPACITY_POLICY_V1,host);
 const available=Math.min(host.totalMegabytes,Math.floor(hostAvailableOrFreeBytesV1()/1048576));
 return stageParallelV1(policy,{cores:host.cores,spareMegabytes:available-floor});
}
