import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const workspace = process.cwd();
const dev = resolve(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev");
const { linkDistributionEntry } = await import(pathToFileURL(resolve(dev, "🚚️distribution/🔗️linkage/🟦️.ts")).href);
const contribution = JSON.parse(await readFile(resolve(workspace, "✏️s/🧑‍💻dev/🎭️variants/🖍️draw/🧬️schema/🔣️.json"), "utf8"));
const result = await linkDistributionEntry({ workspace, entry: contribution.browserEntry, rendererRoot: dev, renderer: "react" });
console.log(JSON.stringify(result, null, 2));
assert.deepEqual(result.problems, []);
