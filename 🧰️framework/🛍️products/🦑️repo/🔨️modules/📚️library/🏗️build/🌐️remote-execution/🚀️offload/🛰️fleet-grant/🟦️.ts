import {CARGO_GRANT_POLICY_V1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🟦️.ts";
import {fleetIdleSlotsV1,type OffloadAdmissionPortsV1} from "../🚦️admission/🟦️.ts";
import {offloadModeV1} from "../📐️policy/🟦️.ts";

/** 🛰️ The modes under which compiler units of an ordinary build go to the fleet: a `never` or `finals` build keeps every ordinary unit here, so its Cargo grant must be the local formula. */
export const OFFLOAD_GRANT_MODES_V1=Object.freeze(["distribute","pin"] as const);

/** 🛰️ The facts a `repo cargo` ingress exports before it asks the capacity gate for its grant: the free action slots of the fleet under the variable the Cargo grant reads (`CARGO_GRANT_POLICY_V1.offload.fleetSlotsEnvironment`). An empty object when offloading is off for ordinary units, no scheduler is published, it does not answer in time or nobody has a free slot, so the grant stays the local formula (the safety fallback). Never throws.
 * @see ../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🟦️.ts (`cargoOffloadGrantV1`) */
export async function offloadFleetGrantFactsV1(environment:Readonly<Record<string,string|undefined>>,ports:OffloadAdmissionPortsV1={},ask:typeof fleetIdleSlotsV1=fleetIdleSlotsV1):Promise<Readonly<Record<string,string>>>{
 if(!(OFFLOAD_GRANT_MODES_V1 as readonly string[]).includes(offloadModeV1(environment)))return Object.freeze({});
 const slots=await ask(environment,ports).catch(()=>null);
 return Object.freeze(slots!==null&&Number.isSafeInteger(slots)&&slots>0?{[CARGO_GRANT_POLICY_V1.offload.fleetSlotsEnvironment]:String(slots)}:{});
}
