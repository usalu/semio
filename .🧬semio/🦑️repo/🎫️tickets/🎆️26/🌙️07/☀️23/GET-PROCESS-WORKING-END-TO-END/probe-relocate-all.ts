import {relocateIdleHomeLanesV1,laneImagePortsV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧩️image/🟦️.ts";
import {laneIdsV1,laneLiveV1,lanePathsV1,laneUsedMsV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts";
const root="/Users/ueli/Library/Caches/semio/state/3f08bbea/b/r/m/u",ports=await laneImagePortsV1(root);
for(const id of laneIdsV1(root))console.log(id,Math.round((Date.now()-laneUsedMsV1(root,id))/60000)+"min live="+laneLiveV1(lanePathsV1(root,id),Date.now()));
console.log("moved",await relocateIdleHomeLanesV1(root,ports,Date.now(),{pressure:true,report:l=>console.log(l),language:"en"}));
