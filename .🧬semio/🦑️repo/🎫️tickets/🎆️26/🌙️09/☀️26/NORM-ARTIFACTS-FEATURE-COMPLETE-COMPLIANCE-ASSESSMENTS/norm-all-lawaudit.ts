import { pathToFileURL } from "node:url";
import { resolve } from "node:path";
const root = resolve("✏️s/🔌️plugins/📕️norm/🧪️tests");
for (const part of ["📥️insert-bindings", "🧭️payload-bindings", "🧭️edit-bindings", "🧾️operation-consistency", "🪆️nested-edit", "🩹️sparse-patch", "🔗️demo-referential-integrity"]) await import(pathToFileURL(resolve(root, part, "🟦️.ts")).href);
const { runLaws } = await import(pathToFileURL(resolve(root, "🧰️law-harness/🟦️.ts")).href);
const result = await runLaws();
console.log(`Passed ${result.projection.laws.length} registered laws across 7 modules`);
