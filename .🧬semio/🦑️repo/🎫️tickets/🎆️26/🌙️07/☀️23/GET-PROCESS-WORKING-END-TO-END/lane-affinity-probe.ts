/** 🔬️ Replays the capacity decision of a lane image birth for every recorded lane affinity of a cache root. */
import {laneImagePortsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧩️image/🟦️.ts";
import {readLanePeaksV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts";
import {nativeImageLaneSizingV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪜️growth/🟦️.ts";
const shard=await import("../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts");
const root=process.argv[2]!,g=(n:number)=>(n/2**30).toFixed(2)+"GiB";
for(const affinity of Object.keys(readLanePeaksV1(root))){
 const ports=(await laneImagePortsV1(root,undefined,undefined,affinity))!,samples=ports.laneSizes!(),s=nativeImageLaneSizingV1(ports.rule,0,samples,ports.platform);
 const need=s.measuredNeedBytes??s.rule.roots[0]!.needBytes,vol=(ports.rule as any).volumeBytes;
 const d=shard.nativeImageShardCapacityV1(ports.platform,s.rule,{needBytes:s.rule.roots[0]!.needBytes,hostFreeBytes:ports.hostFreeBytes()});
 console.log(affinity.slice(-26).padEnd(26),"peak",g(Math.max(...samples)),"ruleNeed",g(s.rule.roots[0]!.needBytes),"want",g(shard.nativeImageShardWantBytesV1(s.rule,s.rule.roots[0]!.needBytes)),"cap",g(shard.nativeImageShardCapBytesV1(ports.platform,s.rule)),"free",g(ports.hostFreeBytes()),"floor",g(shard.nativeImageHostFloorBytesV1(vol)),JSON.stringify("refused" in d?d.refused:"fit "+g((d as any).capacityBytes)));
}
