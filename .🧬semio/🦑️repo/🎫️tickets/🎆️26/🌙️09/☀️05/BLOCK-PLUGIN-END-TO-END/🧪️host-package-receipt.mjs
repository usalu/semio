import { readFile } from "node:fs/promises";
import { createHash } from "node:crypto";
import assert from "node:assert/strict";
const fixture = JSON.parse(await readFile(new URL("./🧪️host-package-receipt.json", import.meta.url)));
for (const item of fixture.contents) {
  const bytes = Buffer.from(item.utf8, "utf8");
  assert.equal(bytes.length, item.length);
  assert.equal(createHash("sha256").update(bytes).digest("hex"), item.sha256);
}
const [old, replacement] = fixture.contents;
assert.equal(old.length === replacement.length, fixture.expect.sameNameAndLength);
assert.equal(old.sha256 === replacement.sha256, fixture.expect.sameDigest);
assert.equal(old.sha256 === replacement.sha256, fixture.expect.oldReceiptMatchesReplacement);
assert.equal(old.sha256 === replacement.sha256, fixture.expect.oldBytesAdmittedByReplacement);
console.log("stale package asset receipt fixture verified");
