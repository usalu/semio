import assert from "node:assert/strict";
import { resolve } from "node:path";
const entry=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition.ts");
const destination=resolve(process.env.IFC_EDITION_HARNESS_DIR ?? resolve(import.meta.dirname,"🗑️generated/edition-spatial-harness"),"edition-session.js");
const result=await Bun.build({entrypoints:[entry],target:"browser",naming:"edition-session.js",define:{IFC_WORKER_VERSION:'"test"'}});
assert.equal(result.success,true);assert.equal(result.outputs.length,1);
await Bun.write(destination,result.outputs[0]!);
console.log("edition session test bundle built");
