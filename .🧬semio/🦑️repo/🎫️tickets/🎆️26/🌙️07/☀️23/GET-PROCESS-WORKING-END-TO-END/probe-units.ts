import {collectUnitsV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🧱️units/🟦️.ts";
const r=await collectUnitsV1("/Users/ueli/Library/Caches/semio/state/3f08bbea/b/r/m",{dryRun:true,needBytes:()=>15*1024**3});
console.log(JSON.stringify({total:r.total,removed:r.removed.length,freedBytes:r.freedBytes,held:r.held,kept:r.kept,busy:r.busyProfiles,profiles:r.profiles}));
