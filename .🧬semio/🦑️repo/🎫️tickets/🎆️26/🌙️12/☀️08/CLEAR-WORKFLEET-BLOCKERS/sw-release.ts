import {releaseHeldPutsV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🚧️quarantine/🟦️.ts";
const [mode,origins,since]=process.argv.slice(2);
const r=await releaseHeldPutsV1("/Users/Shared/semio-store","/Users/ueli/Documents/semio",{origins:origins!.split(","),sinceMs:Date.parse(since!),dryRun:mode!=="apply"});
const by:Record<string,number>={};for(const row of r.rows)by[row.outcome]=(by[row.outcome]??0)+1;
console.log(JSON.stringify({scanned:r.scanned,released:r.released,stale:r.stale,applied:r.applied,deletes:r.deletes,by}));
for(const row of r.rows.filter(x=>x.outcome!=="applied"&&x.outcome!=="superseded").slice(0,60))console.log(row.outcome,row.origin,row.path.slice(0,110));
