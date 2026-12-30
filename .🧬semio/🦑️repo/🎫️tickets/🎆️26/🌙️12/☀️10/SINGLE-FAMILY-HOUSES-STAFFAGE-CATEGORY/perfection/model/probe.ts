/** 🔬️ Probe of the model rules over candidates and published houses: bun probe.ts <file…> [--codes a,b] */
import { readFileSync } from "node:fs";
import { MODEL_CODES, judgeModel, modelBodies } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🧊️model/🟦️.ts";

const args = process.argv.slice(2);
const only = args.includes("--codes") ? args.splice(args.indexOf("--codes"), 2)[1]!.split(",") : undefined;
for (const file of args) {
  const asset = JSON.parse(readFileSync(file, "utf8")).asset;
  const t0 = performance.now();
  const bodies = modelBodies(asset);
  const house = { storeys: asset.building.storeys, stairs: asset.building.stairs ?? [] };
  console.log("==", asset.id, "bodies", Math.round(performance.now() - t0), "ms");
  for (const code of MODEL_CODES) {
    if (only && !only.includes(code.replace("house-model-", ""))) continue;
    if (code === "house-model-ceiling" && !only) continue;
    const t = performance.now();
    const issues = judgeModel(house, bodies, code === "house-model-floor" ? [code, "house-model-ceiling"] : [code]);
    console.log("--", code, issues.length, Math.round(performance.now() - t), "ms");
    for (const i of issues) console.log(`  ${i.code.replace("house-model-", "")} ${i.message.en}`);
  }
}
