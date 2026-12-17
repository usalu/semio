import {readFileSync} from "node:fs";
import {join, resolve} from "node:path";
import {pathToFileURL} from "node:url";

const root=resolve(".cache/b/r/m/u");
const leaseName=process.argv[2];
if(!leaseName||!/^[a-f0-9]{16}$/u.test(leaseName))throw new Error("Expected the managed component capacity lease ID");
const lease=JSON.parse(readFileSync(join(root,"h",`${leaseName}.json`),"utf8"));
if(!lease.label?.startsWith("component/")||!Number.isSafeInteger(lease.pid)||lease.pid<=1||!Number.isSafeInteger(lease.reservedBytes)||lease.reservedBytes<=0)throw new Error("Expected a live component storage reservation");
process.kill(lease.pid,0);

const repo=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
const lanes=join(repo,"⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane");
const storage=resolve("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build");
const load=(path:string)=>import(pathToFileURL(path).href);
const [{laneImagePortsV1,reclaimIdleLaneImagesForHostFreeV1},{laneBirthRequirementV1},{componentLaneMinimumV1},{NATIVE_IMAGE_SHARD_V1,nativeImageHostFloorBytesV1}]=await Promise.all([
 load(join(lanes,"🏊️pool/🧩️image/🟦️.ts")),load(join(lanes,"🏊️pool/📍️placement/🟦️.ts")),load(join(lanes,"🧱️component/📏️minimum/🟦️.ts")),load(join(storage,"💾️storage/🍎️image/🧩️shard/🟦️.ts")),
]);
const ports=await laneImagePortsV1(root);
if(!ports?.rule.hostFreeReservePercent||!ports.holders)throw new Error("Expected managed Darwin lane ownership and a host reserve");
const reserveBytes=JSON.parse(readFileSync(join(storage,"🧩️component-pass/🧬️schema/🔣️.json"),"utf8")).definitions.Policy.const.storageReserveBytes;
const alignment=NATIVE_IMAGE_SHARD_V1.alignBytes;
const minimum=componentLaneMinimumV1(lease.reservedBytes,reserveBytes)+alignment;
const before=ports.hostFreeBytes();
const floor=Math.max(ports.hostFreeFloorBytes?.()??0,nativeImageHostFloorBytesV1(ports.rule.volumeBytes));
const demand=laneBirthRequirementV1({wantedBytes:Math.ceil(minimum/alignment)*alignment,requiredBytes:minimum,hostFreeBytes:before,hostKeepBytes:floor,reservePercent:ports.rule.hostFreeReservePercent,alignBytes:alignment});
console.log({before,floor,percent:ports.rule.hostFreeReservePercent,...demand});
if(process.argv[3]==="--reclaim"){
 process.kill(lease.pid,0);
 const retired=await reclaimIdleLaneImagesForHostFreeV1(root,ports,Date.now(),demand.reclaimBytesAboveFloor);
 console.log({retired,after:ports.hostFreeBytes()});
}
