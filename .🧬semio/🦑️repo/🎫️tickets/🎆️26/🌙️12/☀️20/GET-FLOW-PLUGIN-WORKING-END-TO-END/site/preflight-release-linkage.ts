import { resolve } from "node:path";

const workspace = process.cwd();
const dev = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev";
const contributionPath = "✏️s/🧑‍💻dev/🎭️variants/🌊️flow/🧬️schema/🔣️.json";
const { browserEntry } = await Bun.file(resolve(workspace, contributionPath)).json();
const { linkDistributionEntry } = await import(resolve(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🔗️linkage/🟦️.ts"));
const result = await linkDistributionEntry({
  workspace,
  entry: resolve(workspace, browserEntry),
  rendererRoot: resolve(workspace, dev),
  renderer: "react",
  signal: AbortSignal.timeout(90_000),
  progress: modules => { if (modules % 500 === 0) console.log("Linked", modules, "modules"); },
});
console.log(JSON.stringify(result));
process.exitCode = result.problems.length > 0 ? 1 : 0;
