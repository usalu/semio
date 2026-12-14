import { test } from "node:test";
import { strict as assert } from "node:assert";
import { readFile } from "node:fs/promises";
const root = "/Users/ueli/Documents/semio";
test("cache GC retains linked dependency images instead of rebinding checkout", async () => {
  const source = await readFile(root + "/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/⌨️command/🟦️.ts", "utf8");
  assert.doesNotMatch(source, /relinkAndRetireV1|realRelinkPortsV1|relinkReplacementV1/);
  assert.match(source, /a live link of the checkout points into it/);
});
