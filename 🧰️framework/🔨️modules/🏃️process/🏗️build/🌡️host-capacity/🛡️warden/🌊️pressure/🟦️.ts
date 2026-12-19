import type {HostWardenHostV1,HostWardenMemoryPolicyV1,HostWardenSubjectV1} from "../🟦️.ts";

/** 🧱️ Whether the swap in use reached the hard line (`memorySwapHardBasisPoints` of the physical memory) while the OS pressure is at least warn and the swap is live or ours: the host pages its working set (swap-out at `memoryChurnMegabytesPerSecond`, swap or compressed growth at `memoryGrowthMegabytesPerMinute`) or at least `memorySwapHardOwnedShareBasisPoints` of the backing memory is ours or unknown; stale swap of others never ends work (2026-12-16: g1-m17, 27.9 GB stale swap, 3368 MB available).
 * @see ../🧬️schema/🔣️.json (`Policy.memorySwapHardBasisPoints`) */
export function memorySwapHardV1(policy:HostWardenMemoryPolicyV1,host:HostWardenHostV1):boolean{
 if(host.pressure==="normal"||host.swapUsedMegabytes===null||host.swapUsedMegabytes<Math.floor(host.totalMegabytes*policy.memorySwapHardBasisPoints/10000))return false;
 const live=(host.swapOutMegabytesPerSecond??0)>=policy.memoryChurnMegabytesPerSecond||(host.swapGrowthMegabytesPerMinute??0)>=policy.memoryGrowthMegabytesPerMinute||(host.compressedGrowthMegabytesPerMinute??0)>=policy.memoryGrowthMegabytesPerMinute,owned=host.compressedOwnedMegabytes;
 return live||owned===undefined||owned===null||owned>=Math.floor(((host.compressedMegabytes??0)+host.swapUsedMegabytes)*policy.memorySwapHardOwnedShareBasisPoints/10000);
}

/** 🌊️ Whether memory pressure is happening now: the OS reports critical pressure, the swap reached its hard line ({@link memorySwapHardV1}), or the available memory is below `memoryLowAvailableBasisPoints` of the physical memory while the swap-out rate, the swap growth or the compressed growth reaches its declared line; a swap or compressed level the OS keeps while nothing moves is not pressure.
 * @see ../🧬️schema/🔣️.json (`Policy`)
 * @see ../🧪️tests/🪓️memory-safety/🟦️.test.ts */
export function memorySafetyActiveV1(policy:HostWardenMemoryPolicyV1,host:HostWardenHostV1):boolean{
 return host.pressure==="critical"||memorySwapHardV1(policy,host)||host.availableMegabytes<Math.floor(host.totalMegabytes*policy.memoryLowAvailableBasisPoints/10000)&&((host.swapOutMegabytesPerSecond??0)>=policy.memoryChurnMegabytesPerSecond||(host.swapGrowthMegabytesPerMinute??0)>=policy.memoryGrowthMegabytesPerMinute||(host.compressedGrowthMegabytesPerMinute??0)>=policy.memoryGrowthMegabytesPerMinute);
}

/** 🌊️ Whether the memory itself is short now, which is what lets a swap or backing total reach danger: the available memory is below the guard line of the host (shares of the physical memory between their bounds, the line of the level classification), or the swap-out rate is sustained, or the OS pressure is critical, or the swap reached its hard line ({@link memorySwapHardV1}) (danger); for a hold at guard also the compressed memory growing by `memoryGrowthMegabytesPerMinute` ({@link memoryMovingNowV1}). A swap total the kernel keeps while nothing moves and the memory suffices (stale pages, not paged back in before they are touched) never ends granted work, whatever a momentary `warn` pressure or a small growth says; it holds admissions at guard.
 * @see ../🧬️schema/🔣️.json (`Policy.guardBasisPoints`) */
export function memoryShortNowV1(policy:HostWardenMemoryPolicyV1,host:HostWardenHostV1,swapSustained:boolean):boolean{
 return host.pressure==="critical"||swapSustained||memorySwapHardV1(policy,host)||host.availableMegabytes<Math.min(policy.guardMaximumMegabytes,Math.max(policy.guardMinimumMegabytes,Math.floor(host.totalMegabytes*policy.guardBasisPoints/10000)));
}

/** 🌊️ Whether the memory is short or moving now: {@link memoryShortNowV1} or the compressed memory grows by `memoryGrowthMegabytesPerMinute`; only this holds work at guard, stale swap alone never does.
 * @see ../🧬️schema/🔣️.json (`Policy.memoryGrowthMegabytesPerMinute`) */
export function memoryMovingNowV1(policy:HostWardenMemoryPolicyV1,host:HostWardenHostV1,swapSustained:boolean):boolean{return memoryShortNowV1(policy,host,swapSustained)||(host.compressedGrowthMegabytesPerMinute??0)>=policy.memoryGrowthMegabytesPerMinute;}

/** 🚦️ Whether the law still holds guard after the pressure stopped: `quietSeconds` is below `memoryReleaseSeconds`. */
export function memorySafetyReleasingV1(policy:HostWardenMemoryPolicyV1,quietSeconds:number|undefined):boolean{return quietSeconds!==undefined&&quietSeconds<policy.memoryReleaseSeconds;}

/** 🎯️ The least megabytes a running victim must free: `memoryVictimMinimumMegabytes` or `memoryVictimDeficitBasisPoints` of the deficit, the larger. */
export function memoryVictimFloorV1(policy:HostWardenMemoryPolicyV1,deficitMegabytes:number):number{return Math.max(policy.memoryVictimMinimumMegabytes,Math.floor(deficitMegabytes*policy.memoryVictimDeficitBasisPoints/10000));}

/** 🎟️ Whether a subject is a run that holds no admission yet: its kind needs one (`admission`), the capacity gate granted none (`grantMegabytes`) and the claim the warden booked for it was not refused (`unadmitted` is not `refused`). Such a run waits in the queue of the gate: it is never a victim of the warden, whatever it holds; a refused unadmitted run (an agent's `bun <script>.ts` the gate cannot carry) is a victim like any ungranted subject. */
export function queuedRunV1(subject:Pick<HostWardenSubjectV1,"admission"|"grantMegabytes"|"service"|"unadmitted">):boolean{return subject.admission!==undefined&&subject.grantMegabytes===undefined&&subject.service!==true&&subject.unadmitted!=="refused";}

/** 🏠️ Whether the host-wide compressed memory is ours to relieve: the memory of our own processes that the OS compressed or swapped out (`compressedOwnedMegabytes`, phys_footprint minus resident, unknown counts as ours) reaches `memoryOwnedShareBasisPoints` of what the host holds compressed and swapped out together (the same quantity on both sides: the numerator counts swapped pages too); a compression nobody of ours caused is no reason to end our processes.
 * @see ./🧪️tests/🏷️pause-role-backoff/🟦️.test.ts */
export function compressedOwnedV1(policy:HostWardenMemoryPolicyV1,host:HostWardenHostV1):boolean{
 const backing=(host.compressedMegabytes??0)+(host.swapUsedMegabytes??0),owned=host.compressedOwnedMegabytes;
 return owned===undefined||owned===null||owned*10000>=backing*policy.memoryOwnedShareBasisPoints;
}