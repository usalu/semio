/** 🟢️ The live model findings of house files: bun live.ts <file…> */
import { readFileSync } from "node:fs";
import { modelIssues } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🧊️model/🟦️.ts";

for (const file of process.argv.slice(2)) {
  const asset = JSON.parse(readFileSync(file, "utf8")).asset;
  const t = performance.now(), c = process.cpuUsage();
  const issues = modelIssues(asset);
  console.log("==", file.includes("/assets/") ? "candidate" : "published", asset.id, issues.length, "wall", Math.round(performance.now() - t), "cpu", Math.round(process.cpuUsage(c).user / 1000), "ms");
  for (const issue of issues) console.log(`- \`${issue.code}\` ${issue.message.en}`);
}
