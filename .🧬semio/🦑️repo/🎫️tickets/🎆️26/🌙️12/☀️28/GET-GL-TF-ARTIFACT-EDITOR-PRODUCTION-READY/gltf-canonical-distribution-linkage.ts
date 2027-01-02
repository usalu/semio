import { realpathSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const workspace = process.cwd();
const rendererRoot = dirname(dirname(realpathSync(resolve("node_modules/@semio-tech/framework-os-dev"))));
const linker = pathToFileURL(join(rendererRoot, "🚚️distribution", "🔗️linkage", "🟦️.ts")).href;
const { linkDistributionEntry } = await import(linker);
const { browserEntry } = await Bun.file("✏️s/🧑‍💻dev/🎭️variants/🧊️stdio-gltf/🧬️schema/🔣️.json").json() as { browserEntry: string };
const { modules, problems } = await linkDistributionEntry({
  workspace,
  entry: resolve(browserEntry),
  rendererRoot,
  renderer: "react",
  signal: AbortSignal.timeout(90_000),
  progress: (count: number) => { if (count % 500 === 0) console.log(`Linking ${count} modules`); },
});
console.log(JSON.stringify({ modules, problems }, null, 2));
process.exitCode = problems.length ? 1 : 0;
