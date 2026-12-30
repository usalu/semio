import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { inventory, verifyCheckout, verifyRetainedTrees } from "./pages-guard-rehearsal.mjs";

const expected = JSON.parse(await readFile(new URL("./pages-guard-vectors.json", import.meta.url)));
const clone = value => structuredClone(value);
verifyCheckout(expected, clone(expected));
for (const mutate of [x => x.head = "b".repeat(40), x => x.files.pop(), x => x.files.push({ path: "new", bytes: 0, sha256: "0".repeat(64) }), x => x.files[4].sha256 = "6".repeat(64), x => x.files[0].sha256 = "7".repeat(64)]) {
  const changed = clone(expected); mutate(changed); assert.throws(() => verifyCheckout(expected, changed));
}
assert.throws(() => inventory([...expected.files, { ...expected.files[0], path: "cname" }]));
assert.throws(() => inventory([{ ...expected.files[0], path: "../CNAME" }]));
verifyRetainedTrees(expected.files, [], expected.trees);
verifyRetainedTrees(expected.files, [expected.files[3]], expected.trees);
assert.throws(() => verifyRetainedTrees(expected.files, [{ ...expected.files[3], sha256: "8".repeat(64) }], expected.trees));
assert.throws(() => verifyRetainedTrees(expected.files, [{ ...expected.files[3], path: "old.abcdef/new.js" }], expected.trees));
assert.throws(() => verifyRetainedTrees(expected.files, [], ["/missing/"]));
assert.throws(() => verifyRetainedTrees(expected.files, [], ["/../"]));
console.log("PASS: HEAD, exact inventory, metadata, path aliases and retained-tree collision refusals");
