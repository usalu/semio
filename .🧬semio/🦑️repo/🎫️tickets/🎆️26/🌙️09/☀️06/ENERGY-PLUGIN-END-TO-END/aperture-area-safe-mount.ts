import { strict as assert } from "node:assert";
import { createHash } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { readPatchStageV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🩹️patch/🟦️.ts";
import { readLandPolicyV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";

const root = process.cwd(), folder = resolve(import.meta.dir, "🗑️generated/area-safe");
const descriptor = JSON.parse(readFileSync(resolve(folder, "patch-stage.json"), "utf8"));
assert.equal(descriptor.patchSha256, "127864acb822e966530478c20efae3b1a3ce301630f95007684ac0e5b801237b");
const stage = readPatchStageV1(root, folder, readLandPolicyV1());
assert.equal(stage.changeset.bytes.size, 2);
const sha = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
for (const row of descriptor.files) {
  const before = readFileSync(resolve(root, row.path));
  const after = stage.changeset.bytes.get(row.path);
  assert(after); assert.equal(sha(before), row.pre); assert.equal(sha(after), row.post);
  if (row.path.endsWith("any/🦀️.rs")) {
    const text = before.toString("utf8"), next = Buffer.from(after).toString("utf8");
    assert.equal((text.match(/\bdistance\(/gu) ?? []).length, 3);
    for (const signature of ["pub fn decode_model(document: &Value) -> Result<EpJsonImport, String>", "pub fn deserialize(document: &Value) -> Result<Noticed<EnergyModelSnapshot>, semio_framework_diagnostic::TextError>"]) assert(text.includes(signature) && next.includes(signature));
    assert(next.includes("let area = aperture_area(&corners);"));
  }
}
stage.verify();
for (const row of descriptor.files) writeFileSync(resolve(root, row.path), stage.changeset.bytes.get(row.path)!);
for (const row of descriptor.files) assert.equal(sha(readFileSync(resolve(root, row.path))), row.post);
console.log(JSON.stringify({ mounted: descriptor.files.map((row: { path: string }) => row.path), fixture: descriptor.inputs, postimagesVerified: true }));
