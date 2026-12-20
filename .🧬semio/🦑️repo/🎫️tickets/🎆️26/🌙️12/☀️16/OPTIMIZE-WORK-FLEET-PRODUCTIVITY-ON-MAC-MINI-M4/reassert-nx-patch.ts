import {reassertHeadPathsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🚧️quarantine/🟦️.ts";
import {writeHintV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🎣️tiers/🟦️.ts";
const path="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🩹️patches/nx@23.2.0.patch",dry=!process.argv.includes("--apply");
const rows=await reassertHeadPathsV1("/Users/Shared/semio-store",process.cwd(),{paths:[path],stale:"c78fe4489af8f33c6bed6023d7986d1615fd532815d5706fb6b65fde98c12fd9",dryRun:dry});
console.log(JSON.stringify(rows.map(row=>({...row,path:"nx@23.2.0.patch"}))));
if(!dry&&rows.some(row=>row.outcome==="reasserted"))await writeHintV1(process.cwd(),[path]);
