/** 🥀️ One retirement pass of the unit cache with a lower bound of kept entries (least recently used first), by the collector's own function: `retire <unit cache root> <entries to keep>`. */
import {retireStaleUnitsV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🪢️supersession/🟦️.ts";
import {createCasStoreV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🪢️supersession/../../../../../🏗️build/🗄️cas/🗃️store/🟦️.ts";
import {casRootV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🪢️supersession/../../../../../🏗️build/🗄️cas/🗃️store/🟦️.ts";

const [root,keep]=process.argv.slice(2);
const result=await retireStaleUnitsV1(root!,{workspace:"/Users/ueli/Documents/semio",mode:"enforce",maximumKeys:Number(keep),graceMilliseconds:600_000,unreachedGraceMilliseconds:600_000,host:createCasStoreV1({root:casRootV1()})});
console.log(JSON.stringify({scanned:result.scanned,removed:result.removedKeys,aged:result.aged,surplus:result.surplus,unreached:result.unreached,stale:result.stale,reclaimed:result.reclaimed}));
