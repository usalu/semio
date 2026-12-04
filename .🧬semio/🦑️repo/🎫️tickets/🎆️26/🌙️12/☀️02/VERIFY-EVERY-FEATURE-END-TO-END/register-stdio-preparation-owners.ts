import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import { reconcileBuildOwnerRegistry } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🧾️registry-consistency/🟦️.ts";

const root = fileURLToPath(new URL("../../../../../../../", import.meta.url));
const expected = new Map([
  ["@semio-tech/stdio-semio-conversions", "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🧩️composition/🔗️conversions"],
  ["@semio-tech/stdio-preparation", "🌎️hub/🧩️compositions/🗄️stdio/📦️packages/🦀️rust/🛠️prepare"],
]);
const options = { scope: [...expected.values()], additionsOnly: true };
const preview = reconcileBuildOwnerRegistry(root, { ...options, write: false });
assert.deepEqual(preview.removed, []);
assert.deepEqual(preview.renamed, []);
assert.deepEqual(preview.relocated, []);
assert.deepEqual(preview.repackaged, []);
for (const name of preview.added) assert.ok(expected.has(name));
const written = reconcileBuildOwnerRegistry(root, { ...options, write: true });
for (const [name, path] of expected) assert.equal(written.registry.owners.find(row => row.name === name)?.root, path);
assert.deepEqual(written.findings, []);
console.log(JSON.stringify({ added: written.added, changed: written.changed }));
