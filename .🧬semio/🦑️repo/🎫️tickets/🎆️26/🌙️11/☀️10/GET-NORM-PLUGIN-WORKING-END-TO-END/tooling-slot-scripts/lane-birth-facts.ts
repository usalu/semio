/** 🔎️ Prints the size facts that decide whether a new lane image may be born; reads only. */
const base=process.cwd()+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧩️image/🟦️.ts";
const pool=await import(base),p=await pool.laneImagePortsV1(process.cwd()+"/.cache/b/r/m/u"),g=(n:number|undefined)=>n===undefined?n:+(n/2**30).toFixed(2);
const sh=await import(process.cwd()+"/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts");console.log("volume",p.rule.volumeBytes,"cap",g(sh.nativeImageShardCapBytesV1(p.platform,p.rule)),"shard floor",g(sh.nativeImageHostFloorBytesV1?.(p.rule.volumeBytes)),"max",g(p.rule.maximumImageBytes));
console.log(JSON.stringify({rule:{...p.rule,volume:g(p.rule.volumeBytes),roots:p.rule.roots.map((r:any)=>({...r,need:g(r.needBytes)}))},hostFree:g(p.hostFreeBytes()),floor:g(p.hostFreeFloorBytes?.()),laneSizes:p.laneSizes?.(),measuredNeed:g(p.measuredNeedBytes?.()),budget:g(p.budgetBytes?.()),commitment:p.hostCommitment?.()},null,1));
process.exit(0);
