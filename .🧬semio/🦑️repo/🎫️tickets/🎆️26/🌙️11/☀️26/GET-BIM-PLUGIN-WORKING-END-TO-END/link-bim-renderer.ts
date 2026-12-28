import { resolve } from "node:path";
import { linkDistributionEntry } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🔗️linkage/🟦️.ts";
const workspace = resolve(".");
const entry = Bun.argv[2] ?? "✏️s/🧑‍💻dev/🎭️variants/🏙️bim/🚀️entry/🟦️.ts";
const result = await linkDistributionEntry({ workspace, entry, rendererRoot: resolve(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev"), renderer: "react", progress: modules => { if (modules % 500 === 0) console.log(`Linked ${modules} modules`); } });
console.log(JSON.stringify(result, null, 2));
if (result.problems.length) process.exitCode = 1;
