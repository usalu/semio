import type {HostWardenHostV1,HostWardenMemoryPolicyV1,HostWardenPolicyV1,HostWardenSubjectV1} from "../🟦️.ts";

/** 🌊️ Whether memory pressure is happening now: the OS reports critical pressure, or the available memory is below `memoryLowAvailableBasisPoints` of the physical memory while the swap-out rate, the swap growth or the compressed growth reaches its declared line; a swap or compressed level the OS keeps while nothing moves is not pressure.
 * @see ../🧬️schema/🔣️.json (`Policy`)
 * @see ../🧪️tests/🪓️memory-safety/🟦️.test.ts */
export function memorySafetyActiveV1(policy:HostWardenMemoryPolicyV1,host:HostWardenHostV1):boolean{
 return host.pressure==="critical"||host.availableMegabytes<Math.floor(host.totalMegabytes*policy.memoryLowAvailableBasisPoints/10000)&&((host.swapOutMegabytesPerSecond??0)>=policy.memoryChurnMegabytesPerSecond||(host.swapGrowthMegabytesPerMinute??0)>=policy.memoryGrowthMegabytesPerMinute||(host.compressedGrowthMegabytesPerMinute??0)>=policy.memoryGrowthMegabytesPerMinute);
}

/** 🌊️ Whether the memory itself is short now, which is what lets a swap or backing total reach danger: the available memory is below the guard line of the host (shares of the physical memory between their bounds, the line of the level classification), or the swap-out rate is sustained, or the OS pressure is critical (danger); for a hold at guard also the compressed memory growing by `memoryGrowthMegabytesPerMinute` ({@link memoryMovingNowV1}). A swap total the kernel keeps while nothing moves and the memory suffices (stale pages, not paged back in before they are touched) never ends granted work, whatever a momentary `warn` pressure or a small growth says; it holds admissions at guard.
 * @see ../🧬️schema/🔣️.json (`Policy.guardBasisPoints`) */
export function memoryShortNowV1(policy:HostWardenPolicyV1,host:HostWardenHostV1,swapSustained:boolean):boolean{
 return host.pressure==="critical"||swapSustained||host.availableMegabytes<Math.min(policy.guardMaximumMegabytes,Math.max(policy.guardMinimumMegabytes,Math.floor(host.totalMegabytes*policy.guardBasisPoints/10000)));
}

/** 🌊️ Whether the memory is short or moving now: {@link memoryShortNowV1} or the compressed memory grows by `memoryGrowthMegabytesPerMinute`; only this holds work at guard, stale swap alone never does.
 * @see ../🧬️schema/🔣️.json (`Policy.memoryGrowthMegabytesPerMinute`) */
export function memoryMovingNowV1(policy:HostWardenPolicyV1,host:HostWardenHostV1,swapSustained:boolean):boolean{return memoryShortNowV1(policy,host,swapSustained)||(host.compressedGrowthMegabytesPerMinute??0)>=policy.memoryGrowthMegabytesPerMinute;}

/** 🚦️ Whether the law still holds guard after the pressure stopped: `quietSeconds` is below `memoryReleaseSeconds`. */
export function memorySafetyReleasingV1(policy:HostWardenPolicyV1,quietSeconds:number|undefined):boolean{return quietSeconds!==undefined&&quietSeconds<policy.memoryReleaseSeconds;}

/** 🎯️ The least megabytes a running victim must free: `memoryVictimMinimumMegabytes` or `memoryVictimDeficitBasisPoints` of the deficit, the larger. */
export function memoryVictimFloorV1(policy:HostWardenPolicyV1,deficitMegabytes:number):number{return Math.max(policy.memoryVictimMinimumMegabytes,Math.floor(deficitMegabytes*policy.memoryVictimDeficitBasisPoints/10000));}

/** 🎟️ Whether a subject is a run that holds no admission yet: its kind needs one (`admission`) and the capacity gate granted none (`grantMegabytes`). Such a run waits in the queue of the gate: it is never a victim of the warden, whatever it holds. */
export function queuedRunV1(subject:Pick<HostWardenSubjectV1,"admission"|"grantMegabytes"|"service">):boolean{return subject.admission!==undefined&&subject.grantMegabytes===undefined&&subject.service!==true;}

/** 🏠️ Whether the host-wide compressed memory is ours to relieve: the memory of our own processes that the OS compressed or swapped out (`compressedOwnedMegabytes`, phys_footprint minus resident, unknown counts as ours) reaches `memoryOwnedShareBasisPoints` of what the host holds compressed and swapped out together (the same quantity on both sides: the numerator counts swapped pages too); a compression nobody of ours caused is no reason to end our processes.
 * @see ./🧪️tests/🏷️pause-role-backoff/🟦️.test.ts */
export function compressedOwnedV1(policy:HostWardenPolicyV1,host:HostWardenHostV1):boolean{
 const backing=(host.compressedMegabytes??0)+(host.swapUsedMegabytes??0),owned=host.compressedOwnedMegabytes;
 return owned===undefined||owned===null||owned*10000>=backing*policy.memoryOwnedShareBasisPoints;
}
