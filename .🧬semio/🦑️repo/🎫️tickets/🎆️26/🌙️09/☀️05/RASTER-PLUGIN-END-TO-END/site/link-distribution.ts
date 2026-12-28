/** 🔗️ Runs the canonical distribution linker over the Raster browser entry: repo tools exec --light bun -- <this file>, from the workspace root. */
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const workspace = process.cwd();
const owner = "🧰️framework/🛍️products/💻️os/🔨️modules/";
const { linkDistributionEntry } = await import(pathToFileURL(join(workspace, owner, "🧑‍💻dev/🚚️distribution/🔗️linkage/🟦️.ts")).href);
const result = await linkDistributionEntry({
  workspace,
  entry: join(workspace, "✏️s/🧑‍💻dev/🎭️variants/🖨️raster/🚀️entry/🟦️.ts"),
  rendererRoot: join(workspace, owner, "🧑‍💻dev"),
  renderer: "react",
  progress: (count: number) => { if (count % 500 === 0) console.log(`Linking ${count} modules`); },
});
console.log(JSON.stringify(result, null, 2));
process.exit(result.problems.length ? 1 : 0);
