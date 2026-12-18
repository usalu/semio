import {snapshotPruneV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🪨️lane-store/🟦️.ts";
import policy from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🔣️.json" with {type:"json"};
console.log(await snapshotPruneV1("/Users/ueli/.l/3f08/s",Date.now(),policy as never,{recent:2,recentQuietMs:1800000}));
