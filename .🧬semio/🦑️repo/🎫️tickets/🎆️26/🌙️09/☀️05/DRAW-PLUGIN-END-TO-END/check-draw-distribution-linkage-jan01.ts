/** 🔗️ Links the Draw contribution's browser entry with the distribution's read-only linker. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join, relative, resolve } from "node:path";
import { linkDistributionEntry } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🔗️linkage/🟦️.ts";

const workspace = process.cwd();
const dev = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev");
const variant = resolve("✏️s/🧑‍💻dev/🎭️variants/🖍️draw");
const contribution = JSON.parse(await readFile(join(variant, "🧬️schema/🔣️.json"), "utf8")) as { browserEntry: string; ownerRoot: string };
assert.equal(resolve(contribution.ownerRoot), variant);
assert.ok(contribution.browserEntry.startsWith(contribution.ownerRoot + "/"), "The browser entry must belong to the Draw contribution");
const entry = resolve(contribution.browserEntry);
const result = await linkDistributionEntry({
  workspace, entry, rendererRoot: dev, renderer: "react",
  signal: AbortSignal.timeout(60000),
  progress(count) { if (count % 500 === 0) console.log("Linked modules", count); },
});
console.log(JSON.stringify({ entry: relative(workspace, entry), ...result }, null, 2));
process.exitCode = result.problems.length > 0 ? 1 : 0;
