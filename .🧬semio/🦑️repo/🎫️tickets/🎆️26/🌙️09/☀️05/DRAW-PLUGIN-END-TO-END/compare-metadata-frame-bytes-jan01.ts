import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve("🧰️framework/🔨️modules/🔲️pixels/🖼️image/🧼️metadata");
const { removeImageMetadata: current } = await import(resolve(root, "🟦️.ts"));
const relativeOrientation = "../🧭️orientation/🟦️.ts";
const previousFile = new URL("./🗑️generated/metadata-previous.ts", import.meta.url);
const previousSource = await Bun.stdin.text();
assert(previousSource.includes("private webpFrame("));
await writeFile(previousFile, previousSource.replace(relativeOrientation, resolve(root, relativeOrientation)));
const { removeImageMetadata: previous } = await import(fileURLToPath(previousFile));
const fixture = JSON.parse(await readFile(resolve(root, "🧪️tests/🧫️fixtures/🔣️.json"), "utf8"));
let checked = 0;
for (const row of fixture.cases) {
  const valid = Buffer.from(row.source, "hex");
  for (let at = 0; at <= valid.length; at++) {
    const prefix = valid.subarray(0, at);
    assert.deepEqual(current(prefix), previous(prefix), row.name + " with truncation at " + at);
    checked++;
    if (at === valid.length) continue;
    const damaged = Buffer.from(valid);
    damaged[at] ^= 0xff;
    assert.deepEqual(current(damaged), previous(damaged), row.name + " with a changed byte at " + at);
    checked++;
  }
}
console.log("Matching output for", checked, "complete, truncated, or changed fixtures");
