import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import lodash from "lodash";
const fixture = JSON.parse(readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🧪️tests/🧫️fixtures/retained-post-publish.json", "utf8"));
assert.deepEqual(fixture, { required: true, turns: lodash.range(2).map(turn => turn > 0), calls: 2 });
console.log("retained post-publication neutral expectation verified");
