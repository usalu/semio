/** 🔬 Checks Remodel's neutral placement and wire fixtures using independent libraries. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join } from "node:path";

const [repo, pinned] = process.argv.slice(2);
const require = createRequire(join(pinned, "package.json"));
const { Matrix4, Vector3 } = require("three");
const { Reader, Writer } = require("protobufjs");
const load = path => JSON.parse(readFileSync(join(repo, path), "utf8"));

const placement = load("✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🗿️textured-mesh/🎨️placed-sparse.json");
const transform = new Matrix4().makeScale(2, 2, 2).setPosition(10, -5, 2);
const points = [];
for (let index = 0; index < placement.points.length; index += 3) {
  points.push(...new Vector3().fromArray(placement.points, index).applyMatrix4(transform).toArray());
}
assert.deepEqual(points, placement.placed);

const wire = load("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️backbone/📤️original-outbox/edit-sizes.json");
const accepted = wire.cases.map(({ bytes, accepted }) => {
  const length = Writer.create().uint32(bytes).finish();
  assert.equal(Reader.create(length).uint32(), bytes);
  assert.equal(6 + length.byteLength + bytes <= 64 * 1024 * 1024, accepted);
  return Buffer.from(length).toString("hex");
});
assert.equal(accepted.at(-1), "80808001");
const archiveVectors = load("🧰️framework/🔨️modules/🪢️wire-contracts/🧪️tests/📏️archive-byte-length/🔣️.json");
const { documentArchiveEncodedByteLengthV1 } = await import(join(repo, "🧰️framework/🔨️modules/🪢️wire-contracts/🟦️.ts"));
const archiveSizes = archiveVectors.map(row => {
  const parent_pack = new Uint8Array(row.parent_pack_bytes);
  const parent_spr = new Uint8Array(row.parent_spr_bytes);
  const writer = Writer.create().uint32(1).bytes(parent_pack).bytes(parent_spr).uint32(row.members.length);
  const writeReference = reference => writer.string(reference.artifact_id).string(reference.artifact_kind).string(reference.standard).string(reference.subset);
  const members = row.members.map(({ envelope_bytes, ...entry }) => {
    const envelope_pack = new Uint8Array(envelope_bytes);
    writer.uint32(entry.ordinal);
    writeReference(entry.reference);
    writeReference(entry.owner.parent);
    writer.string(entry.owner.slot).string(entry.owner.child_id).bytes(envelope_pack);
    return { ...entry, envelope_pack };
  });
  const expected = writer.finish().length;
  assert.equal(documentArchiveEncodedByteLengthV1({ parent_pack, parent_spr, members }), expected);
  return expected;
});
console.log(JSON.stringify({ placed: points, encodedLengths: accepted, archiveSizes }));
