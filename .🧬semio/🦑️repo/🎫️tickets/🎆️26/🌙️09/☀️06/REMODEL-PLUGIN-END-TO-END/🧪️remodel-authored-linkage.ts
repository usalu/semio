import { linkDistributionEntry } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🔗️linkage/🟦️.ts";

const started = performance.now();
const result = await linkDistributionEntry({
  workspace: process.cwd(),
  entry: "✏️s/🧑‍💻dev/🎭️variants/📸️remodel/🚀️entry/🟦️.ts",
  rendererRoot: "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev",
  renderer: "react",
  signal: AbortSignal.timeout(60000),
});
console.log(JSON.stringify({ modules: result.modules, problems: result.problems, linkMs: Math.round(performance.now() - started) }));
const recheck = performance.now();
await result.recheckSources(AbortSignal.timeout(15000));
console.log(JSON.stringify({ recheckMs: Math.round(performance.now() - recheck) }));
if (result.problems.length > 0) process.exitCode = 1;
