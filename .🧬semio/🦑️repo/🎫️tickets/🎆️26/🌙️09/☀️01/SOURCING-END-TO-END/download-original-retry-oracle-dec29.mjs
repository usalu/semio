import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import lodash from "lodash";
const law = JSON.parse(readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🧪️tests/🧫️fixtures/download-original-retry.json", "utf8"));
const pending = lodash.range(law.busyTurns).map(() => "pending");
assert.deepEqual(lodash.countBy([...pending, law.expected]), { pending: law.busyTurns, published: 1 });
assert.equal(law.cancelExpected, "empty");
assert.deepEqual([law.cancelDeniedCallbacks, law.cancelAdmittedCallbacks], lodash.range(2));
console.log("original download retry fixture verified");
