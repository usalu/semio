import schema from "./🔣️.json" with {type: "json"};
import family from "../../📏️workspace-scale/🧬️schema/🔣️.json" with {type: "json"};
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

/** 🗄️ One declared loose-file area (a directory of independent cache files) whose bytes count against the host cap; its own cap and age bound the area itself. */
export type CasAreaPolicyV1=Readonly<{id:string;capBytes:number|null;maxAgeMs:number|null}>;
/** 🌡️ The used shares of the partition that holds the store: a collection starts at `highUsedFraction` and frees least-recently-accessed objects down to `lowUsedFraction`; at `criticalUsedFraction` a write or a build that would add to it first waits for such a collection and is refused when that frees too little. */
export type CasPartitionPolicyV1=Readonly<{highUsedFraction:number;lowUsedFraction:number;criticalUsedFraction:number}>;
/** 🧑‍🏭️ The role of a machine for the store: a worker (transient inputs only), a builder (transient inputs and the unit caches of its releases) or the cache host (additionally the fleet cache server's blobs). */
export type CasRoleV1="worker"|"builder"|"cache-host";
/** 🧑‍🏭️ What one role needs: the share of the partition the store may use, the share `freePercent` of the room above the high watermark it may claim (0 = none), how many full release caches the checkouts of the machine keep, whether it hosts the fleet cache server, and its hard free-space reserve (the largest of `reservePercent` of the partition, `reserveFloorBytes` bounded by `reserveFloorMaxPercent` of the partition and the machine budget's host free floor, at most half the partition). `keepFreeBytes` (the cache host only) is free room the store's limit leaves beyond the reserve: it moves the limit and with it the collections, never the reserve or the refusal of writes. */
export type CasRoleSizingV1=Readonly<{id:CasRoleV1;sharePercent:number;freePercent:number;releases:number;server:boolean;reservePercent:number;reserveFloorBytes:number;keepFreeBytes?:number}>;
/** 📐️ How the cap in force is sized: the floor of a role is `transientBytes` + `releases` x `releaseBytes` (+ `serverBytes` for the server host); a role record in the store lives `roleTtlMs` unless renewed; the floor of a role's hard reserve never exceeds `reserveFloorMaxPercent` of the partition, so the reserve scales down with a small volume; the cap in force also keeps `growthMarginPercent` of the partition free above the reserve for what the store does not own (sparse volume images that never return blocks, builds, temporaries), 3 % being about 28 GiB on the 926 GiB host, two hours of the 12 GiB/h those consumers measured on 2026-12-19 (single source: the sibling schema document, definition `Policy`). */
export type CasSizingV1=Readonly<{transientBytes:number;releaseBytes:number;serverBytes:number;roleTtlMs:number;reserveFloorMaxPercent:number;defaultRole:CasRoleV1;roles:readonly CasRoleSizingV1[]}>;
/** 🗄️ The size cap (the declared ceiling; the cap in force is `casEffectiveCapBytesV1`: the larger of the role's share of the partition and the role's floor, at most what the host can give while it stays below its high watermark, never below `minimumCapBytes` and never above this ceiling), watermarks, grace times and cadences of the host-wide store (single source: the sibling schema document, definition `Policy`). */
export type CasPolicyV1=Readonly<{version:1;capBytes:number;minimumCapBytes:number;sizing:CasSizingV1;enforceTickMilliseconds:number;volumeReliefReserveFactor:number;incrementBytes:number;transientLeaseMs:number;transientGraceMs:number;requesterLeaseMs:number;transientSegmentBytes:number;sweepEveryMs:number;watermarkTickMs:number;watermarkDebounceMs:number;watermarkStallMs:number;sweepStepBytes:number;sliceMilliseconds:number;sliceShards:number;sliceCooldownMs:number;sliceBackoffMaxMs:number;sliceBackoffGrowthBytes:number;sliceCensusMaximumMs:number;sliceConcurrency:number;holderTtlMs:number;holderRenewMs:number;holderCacheMs:number;holderProtectedShare:number;admissionBudgetMs:number;highWatermark:number;lowWatermark:number;partition:CasPartitionPolicyV1;heldCapBytes?:number;minAgeMs:number;leaseMaxMs:number;touchGranularityMs:number;temporaryMaxAgeMs:number;ledgerQuietMs:number;lockStaleMs:number;lockProgressStaleMs:number;lockWaitMs:number;progressMs:number;checkEvery:number;statConcurrency:number;walkConcurrency:number;walkBuffer:number;fanOutHexLength:number;areas:readonly CasAreaPolicyV1[]}>;
/** 🗣️ The EN+DE texts of the store; the schema document is their single source. */
export const CAS_MESSAGES_V1=Object.freeze(schema.definitions.Messages.const);
/** 🗄️ The default policy: a 256 GiB object cap ceiling, 90 % high and 75 % low watermark. */
export const CAS_POLICY_V1:CasPolicyV1=Object.freeze(JSON.parse(JSON.stringify(schema.definitions.Policy.const)) as CasPolicyV1);
/** 🧾️ The accounting area whose source inventories are retired by graph custody. */
export const CAS_GRAPH_CLOSURE_AREA_V1=schema.definitions.GraphClosureArea.const;

/** 🧮️ Fills a message template of the schema with values. */
export function casTextV1(key:keyof typeof CAS_MESSAGES_V1,language:"en"|"de",values:Readonly<Record<string,string|number>>={}):string{
 return CAS_MESSAGES_V1[key][language].replace(/\{(\w+)\}/gu,(_all,name:string)=>String(values[name]??""));
}

/** ✅️ Rejects a policy whose numbers cannot work together (watermarks out of order, non-finite bounds). */
export function requireCasPolicyV1(policy:CasPolicyV1):CasPolicyV1{
 const finite=(value:number):boolean=>Number.isFinite(value)&&value>=0;
 if(!(policy.capBytes>0)||!policy.sizing.roles.some(role=>role.id===policy.sizing.defaultRole)||policy.sizing.roles.some(role=>!(role.sharePercent>0&&role.sharePercent<=100)||!(role.freePercent>=0&&role.freePercent<=100)||!(role.releases>=0)||!(role.reservePercent>=0&&role.reservePercent<=50)||!(role.reserveFloorBytes>=0)||!((role.keepFreeBytes??0)>=0))||!(policy.sizing.transientBytes>=0&&policy.sizing.releaseBytes>=0&&policy.sizing.serverBytes>=0&&policy.sizing.roleTtlMs>0&&policy.sizing.reserveFloorMaxPercent>0&&policy.sizing.reserveFloorMaxPercent<=50)||!(policy.minimumCapBytes>=0)||!(policy.enforceTickMilliseconds>0)||!(policy.incrementBytes>0)||!(policy.transientLeaseMs>0)||!(policy.transientGraceMs>=0)||!(policy.transientSegmentBytes>0)||!(policy.sweepEveryMs>0)||!(policy.watermarkTickMs>0)||!(policy.watermarkDebounceMs>=0)||!(policy.watermarkStallMs>0)||!(policy.sweepStepBytes>0)||!(policy.sliceBackoffMaxMs>=policy.sliceCooldownMs)||!(policy.sliceBackoffGrowthBytes>0)||!(policy.sliceCensusMaximumMs>0)||!(policy.admissionBudgetMs>=0)||!(policy.holderProtectedShare>=0&&policy.holderProtectedShare<=1)||!(policy.lowWatermark>0)||!(policy.lowWatermark<policy.highWatermark)||!(policy.highWatermark<=1))throw refuseBuildV1("invalid","cas.valid-cache-store-watermarks-required");
 const {lowUsedFraction:low,highUsedFraction:high,criticalUsedFraction:critical}=policy.partition;
 if(!(low>0)||!(low<high)||!(high<critical)||!(critical<=1))throw refuseBuildV1("invalid","cas.valid-partition-watermarks-required");
 for(const value of [policy.minAgeMs,policy.leaseMaxMs,policy.touchGranularityMs,policy.temporaryMaxAgeMs,policy.ledgerQuietMs,policy.lockStaleMs,policy.lockProgressStaleMs,policy.lockWaitMs,policy.progressMs,policy.transientLeaseMs,policy.requesterLeaseMs,policy.holderTtlMs,policy.holderRenewMs,policy.holderCacheMs])if(!finite(value))throw refuseBuildV1("invalid","cas.finite-cache-store-bounds-required");
 if(!Number.isInteger(policy.checkEvery)||policy.checkEvery<1||!Number.isInteger(policy.fanOutHexLength)||policy.fanOutHexLength<1||policy.fanOutHexLength>3)throw refuseBuildV1("invalid","cas.valid-cache-store-cadence-required");
 if(!Number.isFinite(policy.volumeReliefReserveFactor)||policy.volumeReliefReserveFactor<1)throw refuseBuildV1("invalid","cas.a-volume-relief-level-of-at-least");
 return policy;
}

/** 🧲️ One place whose finished files may join the shared store: a directory below the workspace root. */
export type CasPlaceV1=Readonly<{id:string;path:string;mode:"hardlink"|"reflink";exclude:readonly string[];reason:string}>;
/** 🧲️ The adoption rules: files from `minBytes` on that nobody wrote for `quietMs`, not matching `skipPattern`, in the declared places share one host object. A place that is immutable by construction (`hardlink`) gets hard links with write permission cleared, so an in-place writer fails instead of corrupting every sharer; every other place (`reflink`) only gets copy-on-write clones, which no write can leak through, and is skipped on a volume that cannot clone. */
export type CasAdoptionPolicyV1=Readonly<{minBytes:number;quietMs:number;clearWriteBits:boolean;skipPattern:string;places:readonly CasPlaceV1[]}>;
/** 🧲️ The default adoption rules of the schema. */
export const CAS_ADOPTION_V1:CasAdoptionPolicyV1=Object.freeze(JSON.parse(JSON.stringify(schema.definitions.Adoption.const)) as CasAdoptionPolicyV1);

/** 📐️ The declared disk budget of the partition that holds the store: the largest need of any stage in bytes, the divisor that makes the cushion of it and the factor of the partition size from which the budget is derived (single source: the sibling schema document, definition `Budget`). */
export type CasBudgetV1=Readonly<{version:1;largestNeedBytes:number;cushionDivisor:number;minimumTotalFactor:number}>;
/** 📐️ The default disk budget of the schema. */
export const CAS_BUDGET_V1:CasBudgetV1=Object.freeze(JSON.parse(JSON.stringify(schema.definitions.Budget.const)) as CasBudgetV1);
/** 🛡️ The safety factor of the workspace scale family, the factor of the reserve (one number for every ceiling that must hold the workspace). @see ../../📏️workspace-scale/🧬️schema/🔣️.json */
export const CAS_RESERVE_FACTOR_V1:number=family.definitions.Family.const.safetyFactor;
