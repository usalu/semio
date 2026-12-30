import {writeFile} from "node:fs/promises";
import {resolve} from "node:path";
const workspace = resolve(process.argv[4] ?? ".");
const { linkDistributionEntry } = await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🔗️linkage/🟦️.ts"));
const result = await linkDistributionEntry({ workspace, entry: resolve(workspace, process.argv[3] ?? "✏️s/🧑‍💻dev/🎭️variants/🪵️sourcing/🚀️entry/🟦️.ts"), rendererRoot: resolve(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev"), renderer: "react" });
await writeFile(process.argv[2]!, JSON.stringify({ modules: result.modules, problems: result.problems }, null, 2) + "\n");
console.log({ modules: result.modules, problemCount: result.problems.length, first: result.problems.slice(0, 8) });
if (result.problems.length) process.exitCode = 1;
