import{laneImagePortsV1,laneImageHostRoomBytesV1}from"/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧩️image/🟦️.ts";
import{nativeImageShardFoldV1,readNativeImageShardLedgerV1}from"/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts";
const ports=await laneImagePortsV1("/Users/ueli/Documents/semio/.cache/b/r/m/u");
console.log("[probe] commitment",JSON.stringify(ports?.hostCommitment?.()),"room",laneImageHostRoomBytesV1(ports!),"free",ports?.hostFreeBytes(),"keep",ports?.hostFreeFloorBytes?.());
for(const r of nativeImageShardFoldV1(readNativeImageShardLedgerV1(ports!.directory)).values())console.log("[probe] shard",r.id,r.path,r.capacityBytes);
