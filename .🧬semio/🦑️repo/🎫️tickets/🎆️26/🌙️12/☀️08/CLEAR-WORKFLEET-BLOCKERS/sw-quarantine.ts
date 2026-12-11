import {gitHeadHashV1,quarantineStalePutsV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🚧️quarantine/🟦️.ts";
const worktree="/Users/ueli/Documents/semio",store="/Users/Shared/semio-store",apply=process.argv[2]==="apply";
const report=await quarantineStalePutsV1(store,worktree,{origins:["g1-m10","g1-m16"],sinceMs:Date.parse("2026-12-10T03:00:00Z"),dryRun:!apply,headSha256:gitHeadHashV1(worktree)});
for(const row of report.rows)console.log(row.outcome,row.origin,row.hlc.split("-")[0],row.stale.slice(0,8),"->",row.restored.slice(0,8),row.path);
console.log({scanned:report.scanned,candidates:report.candidates,restored:report.restored,changed:report.changed,missing:report.missing});
