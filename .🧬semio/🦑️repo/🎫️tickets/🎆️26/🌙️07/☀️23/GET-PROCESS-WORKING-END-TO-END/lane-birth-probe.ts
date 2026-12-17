/** 🔭️ Prints the numbers the lane-image birth check sees for the rust cache root, so a host-free refusal can be explained. */
import {laneImagePortsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧩️image/🟦️.ts";
import {nativeImageShardSizedBytesV1,nativeImageShardWantBytesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📐️elastic/🟦️.ts";
const root=process.argv[2]!,ports=await laneImagePortsV1(root);
if(ports===undefined){console.log("no ports");process.exit(0);}
const g=(n:number)=>(n/2**30).toFixed(2)+"GiB",r=ports.rule as any;
console.log({free:g(ports.hostFreeBytes()),keep:g(ports.hostFreeFloorBytes?.()??0),reservePercent:r.hostFreeReservePercent,need:g(r.roots?.[0]?.needBytes??0),measured:ports.measuredNeedBytes?.()===undefined?"-":g(ports.measuredNeedBytes()!),rule:JSON.stringify(r).slice(0,600)});
const c=ports.hostCommitment?.();
if(c!==undefined)console.log({committed:g(c.committedBytes),ceiling:g(c.ceilingBytes)});
const shard=await import("../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts");
const need=ports.measuredNeedBytes?.()??r.roots[0].needBytes;
console.log({floor:g(shard.nativeImageHostFloorBytesV1(r.volumeBytes)),want:g(shard.nativeImageShardWantBytesV1(r,need)),cap:g(shard.nativeImageShardCapBytesV1(process.platform,r)),hostRoom:ports.hostCommitment===undefined?"-":"see commitment",decision:JSON.stringify(shard.nativeImageShardCapacityV1(process.platform,r,{needBytes:need,hostFreeBytes:ports.hostFreeBytes(),hostRoomBytes:c===undefined?undefined:c.ceilingBytes-c.committedBytes}))});
