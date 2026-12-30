/** 🔒️ Which houses would fail with `LAYOUT_REQUIRED`, and the model rules' time per house: bun required.ts <file…> */
import { readFileSync } from "node:fs";
import { layoutIssues } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🗺️layout/🟦️.ts";
import { modelIssues } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🧊️model/🟦️.ts";

for (const file of process.argv.slice(2)) {
  const asset = JSON.parse(readFileSync(file, "utf8")).asset;
  const layout = layoutIssues(asset, true);
  const count = (issues: readonly { code: string }[]) => Object.entries(Object.groupBy(issues, (issue) => issue.code)).map(([code, list]) => `${code} ${list!.length}`).join(", ") || "none";
  const before = process.cpuUsage();
  const model = modelIssues(asset);
  const used = process.cpuUsage(before);
  console.log(file.includes("/assets/") ? "candidate" : "published", asset.id, "| layout required:", count(layout), "| model:", count(model), "| cpu", ((used.user + used.system) / 1e6).toFixed(1), "s");
}
