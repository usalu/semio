import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import lodash from "lodash";
const { cases } = JSON.parse(readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🧪️tests/🧫️fixtures/retained-phase-trace.json", "utf8"));
assert.deepEqual(lodash.map(cases, "label"), ["retained-command.work", "retained-command.publish", "retained-command.after-publish"]);
console.log("retained phase trace fixture verified");
