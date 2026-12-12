import {laneImagePortsV1,laneImageDirectoryV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧩️image/🟦️.ts";
import {repositoryCacheBudgetV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts";
import {laneIdsV1,readLaneV1,laneUsedMsV1,laneLiveV1,lanePathsV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts";
import {predictLaneDiskImageV1,homeLaneOfWorkspaceV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/📍️placement/🔌️real/🟦️.ts";
import {join} from "node:path";
const ws=process.argv[2]!,d=repositoryCacheBudgetV1(ws).partitions.rust.directory,root=join(d,"m","u");
const ports=await laneImagePortsV1(root);
console.log(JSON.stringify({d,dir:laneImageDirectoryV1(root),enabled:ports?.rule.enabled,hostFree:ports?.hostFreeBytes(),floor:ports?.hostFreeFloorBytes?.(),predicted:predictLaneDiskImageV1(ws),home:homeLaneOfWorkspaceV1(ws)}));
for(const id of laneIdsV1(root)){const l=readLaneV1(root,id);console.log(id,l?.workspace,Math.round((Date.now()-laneUsedMsV1(root,id))/60000)+"min",laneLiveV1(lanePathsV1(root,id),Date.now()));}
