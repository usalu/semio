/** 🔬️ Replays the cutBirth check of a lane image birth with the caller's lane sizes and a sweep of minimum free bytes. */
import {laneImagePortsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧩️image/🟦️.ts";
import {laneBirthCapacityV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/📍️placement/🟦️.ts";
import {nativeImageLaneSizingV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪜️growth/🟦️.ts";
const shard=await import("../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts");
const {nativeImageShardWantBytesV1,nativeImageShardSizedBytesV1}=shard;
const ports=(await laneImagePortsV1(process.argv[2]!))!,g=(n:number)=>(n/2**30).toFixed(2)+"GiB";
const samples=ports.laneSizes!();console.log({samples:samples.map(g),percent:ports.rule.hostFreeReservePercent,free:g(ports.hostFreeBytes()),keep:g(ports.hostFreeFloorBytes!())});
const sizing=nativeImageLaneSizingV1(ports.rule,0,samples,ports.platform);
console.log({sizedNeed:sizing.rule.roots[0]!.needBytes&&g(sizing.rule.roots[0]!.needBytes),measured:sizing.measuredNeedBytes&&g(sizing.measuredNeedBytes),headroom:sizing.rule.headroomPercent});
const align=shard.NATIVE_IMAGE_SHARD_V1.alignBytes;
for(const mf of [undefined,2**30,8*2**30,16*2**30,24*2**30]){
 const cap=mf===undefined?0:mf+align,rule=sizing.rule;
 const birth=cap===0?rule:{...rule,headroomPercent:0,roots:rule.roots.map((r,i)=>({...r,needBytes:Math.max(nativeImageShardWantBytesV1(rule,r.needBytes),i===0?cap:0)}))};
 const born=()=>sizing.measuredNeedBytes,measured=cap===0?born():nativeImageShardWantBytesV1(rule,born()!);
 const wanted=nativeImageShardSizedBytesV1(ports.platform,birth,{needBytes:birth.roots[0]!.needBytes,...measured===undefined?{}:{measuredBytes:measured}});
 const r=laneBirthCapacityV1({wantedBytes:wanted,hostFreeBytes:ports.hostFreeBytes(),hostKeepBytes:ports.hostFreeFloorBytes!(),reservePercent:ports.rule.hostFreeReservePercent!,alignBytes:align,...cap>0?{requiredBytes:cap}:{}});
 console.log({minimumFree:mf&&g(mf),wanted:g(wanted),result:r.kind==="fit"?"fit "+g(r.capacityBytes):"short avail "+g(r.availableBytes)});
}
