import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";

const limit = 48 * 1024;
const file = process.argv[2];
const examples = {
  jpeg: Buffer.from([255, 216, 255]),
  webp: Buffer.from("RIFF1111WEBP", "ascii"),
  png: Buffer.from([137, 80, 78, 71]),
  unknown: Buffer.alloc(0),
};

const cases = [];
for (const [kind, signature] of Object.entries(examples)) {
  for (const length of [limit - 1, limit, limit + 1, limit + 2, limit + 3]) {
    const bytes = Buffer.alloc(length, 49);
    signature.copy(bytes);
    const canonical = bytes.toString("base64");
    for (const invalid of [false, true]) {
      const encoded = invalid ? canonical.slice(0, 20) + "!" + canonical.slice(21) : canonical;
      const independentlyDecoded = Buffer.from(encoded, "base64");
      assert.equal(independentlyDecoded.toString("base64") === encoded, !invalid);
      const preflight = length > limit && (kind === "jpeg" || kind === "webp");
      if (preflight && !invalid) assert.ok(independentlyDecoded.length > limit);
      cases.push({ kind, length, invalid, prefix: canonical.slice(0, 16), preflight });
    }
  }
}

if (process.argv.includes("--generate")) writeFileSync(file, JSON.stringify({ cases }, null, 2) + "\n");
assert.deepEqual(JSON.parse(readFileSync(file, "utf8")), { cases });
console.log("Node Buffer confirmed " + cases.length + " thumbnail preflight cases.");
