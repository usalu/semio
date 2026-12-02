import { withoutJobserverEnvironmentV1 } from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎰️jobserver/🟦️.ts";
import { readLiveHostCapacityReservationV1 } from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts";
import { BUILD_HOST_CAPACITY_POLICY_V1 } from "../../../../../🏗️build/🌡️host-capacity/🎛️control/🟦️.ts";

/** 🎟️ Bounds a Cargo tool install to its admitted CPUs and detaches inherited jobservers. */
export function cargoToolInstallEnvironmentV1(environment:Readonly<Record<string,string|undefined>>,grant:Readonly<{cpu:number;jobs:number}>|undefined):Record<string,string|undefined>{
 const limit=grant&&Number.isFinite(grant.cpu)&&Number.isSafeInteger(grant.jobs)&&grant.cpu>=1&&grant.jobs>=1?Math.max(1,Math.min(Math.floor(grant.cpu),grant.jobs)):1;
 const requested=Number(environment.CARGO_BUILD_JOBS),jobs=Number.isSafeInteger(requested)&&requested>0?Math.min(limit,requested):limit;
 return {...withoutJobserverEnvironmentV1(environment),CARGO_BUILD_JOBS:String(jobs)};
}

/** 🧭️ Reads the live capacity owner before preparing an installation child. */
export function currentCargoToolInstallEnvironmentV1(environment:Readonly<Record<string,string|undefined>>):Record<string,string|undefined>{
 return cargoToolInstallEnvironmentV1(environment,readLiveHostCapacityReservationV1(environment,BUILD_HOST_CAPACITY_POLICY_V1));
}
