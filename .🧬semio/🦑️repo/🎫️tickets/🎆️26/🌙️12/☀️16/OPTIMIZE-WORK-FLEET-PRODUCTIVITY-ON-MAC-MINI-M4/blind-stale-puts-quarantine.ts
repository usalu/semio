import {writeHintV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🎣️tiers/🟦️.ts";
import {quarantineStalePutsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🚧️quarantine/🟦️.ts";
const worktree=process.cwd(),dry=!process.argv.includes("--apply");
const report=await quarantineStalePutsV1("/Users/Shared/semio-store",worktree,{origins:(process.argv[2]??"g1-m04").split(","),sinceMs:Date.parse(process.argv[3]??"2026-12-17T00:00:00Z"),dryRun:dry});
console.log(JSON.stringify({...report,rows:undefined}));
if(!dry){const paths=report.rows.filter(row=>row.outcome==="restored"||row.outcome==="reasserted").map(row=>row.path);if(paths.length>0)await writeHintV1(worktree,paths);}
for(const row of report.rows)console.log(row.outcome,row.hlc,row.stale.slice(0,8),"->",row.restored.slice(0,8),row.path.slice(-90));
