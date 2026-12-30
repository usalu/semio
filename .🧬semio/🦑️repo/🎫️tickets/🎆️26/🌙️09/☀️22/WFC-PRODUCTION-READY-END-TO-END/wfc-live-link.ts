/** 🔗️ Rechecks the actual WFC React entry through the distribution source linker. */
import { resolve } from "node:path";
import { linkDistributionEntry } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🔗️linkage/🟦️.ts";
const workspace = process.cwd();
const result = await linkDistributionEntry({ workspace, entry: resolve(workspace, "✏️s/🧑‍💻dev/🎭️variants/🀄️wfc/🚀️entry/🟦️.ts"), rendererRoot: resolve(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev"), renderer: "react" });
console.log(JSON.stringify(result));
if (result.problems.length) process.exitCode = 1;
