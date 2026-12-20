import {snapshotPruneV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🪨️lane-store/🟦️.ts";
const base=process.argv[2]!,quietMs=Number(process.argv[3]);
const gone=await snapshotPruneV1(base,Date.now(),undefined,{progress:name=>console.log("retiring",name),pressure:{targetAvailableBytes:Number.MAX_SAFE_INTEGER,quietMs,availableBytes:()=>0}});
console.log(JSON.stringify(gone));
