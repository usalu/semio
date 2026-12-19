import {statSync,statfsSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import {machinePathV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {requireMaterializedPathV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {nativeImageVolumeUsedBytesSyncV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/⚖️availability/📏️usage/🟦️.ts";
import {nativeImageReclaimDueV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/♻️reclaim/📋️policy/🟦️.ts";
import compactionSchema from "../../../../../🏗️build/🌡️host-capacity/🧹️disk-recovery/🗜️image-compaction/🧬️schema/🔣️.json" with {type:"json"};
const IMAGE_COMPACTION_RULE_V1=compactionSchema.policy.rule;
/** ⏳️ The mounted free bytes below which a Rust reclaim wait is permitted. */
export const RUST_RECLAIM_PRESSURE_FREE_BYTES_V1=6442450944;
import type {RepositoryCachePartitionIdV1} from "../🟦️.ts";
import policy from "../🔣️policy.json" with {type:"json"};
import {rustPartitionPlacementV1} from "../📂️paths/📍️placement.ts";

type ReclaimRule=Readonly<{reclaimFloorBytes:number;reclaimRatioPercent:number;reclaimTightHostFreeBytes:number}>;
/** 🧲️ Selects the authored measured reclaim rule for a partition. */
export function repositoryPartitionReclaimRuleV1(partition:RepositoryCachePartitionIdV1):ReclaimRule{void partition;return IMAGE_COMPACTION_RULE_V1;}
/** 🔎️ Reclaims only when the mounted backing has measurable eligible slack. */
export function repositoryPartitionReclaimDueV1(workspace:string,partition:RepositoryCachePartitionIdV1):boolean{
 try{const declared=policy.partitions[partition],directory=partition==="rust"?(rustPartitionPlacementV1()??machinePathV1(requireMaterializedPathV1(resolve(workspace)),declared.directory)):machinePathV1(requireMaterializedPathV1(resolve(workspace)),declared.directory),mount=join(directory,"m");if(statSync(mount).dev===statSync(directory).dev)return false;const rule=repositoryPartitionReclaimRuleV1(partition),host=statfsSync(dirname(directory)),shards=(declared as {imageShards?:{enabled:boolean}}).imageShards;const bloated=(image:string,at:string)=>{try{if(statSync(at).dev===statSync(dirname(at)).dev)return false;const used=nativeImageVolumeUsedBytesSyncV1(at,statfsSync(at));return used!==undefined&&nativeImageReclaimDueV1(rule,statSync(image).blocks*512,used,host.bavail*host.bsize);}catch{return false;}};if(shards?.enabled)throw Error("Scoped shard reclaim inspection unavailable");return bloated(join(directory,"fixed.dmg"),mount);}catch(error){if(error instanceof Error&&error.message==="Scoped shard reclaim inspection unavailable")throw error;return false;}
}
/** ⏳️ Tests whether measured Rust pressure permits a bounded reclaim wait. */
export function repositoryRustReclaimWaitDueV1({hostFreeBytes,hostTotalBytes,mountedFreeBytes,allocatedBytes,usedBytes}:Readonly<{hostFreeBytes:number;hostTotalBytes:number;mountedFreeBytes:number;allocatedBytes:number;usedBytes:number|undefined}>):boolean{if(usedBytes===undefined)return false;const rule={...IMAGE_COMPACTION_RULE_V1,pressureFreeBytes:RUST_RECLAIM_PRESSURE_FREE_BYTES_V1};return hostFreeBytes<Math.min(hostTotalBytes,rule.reclaimTightHostFreeBytes)&&nativeImageReclaimDueV1(rule,allocatedBytes,usedBytes,hostFreeBytes)||mountedFreeBytes<rule.pressureFreeBytes&&allocatedBytes-usedBytes>=rule.reclaimFloorBytes;}
