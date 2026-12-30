import test from "node:test";
import assert from "node:assert/strict";
import { decodeDocumentArchiveBytes, documentArchiveEncodedLength, encodeDocumentArchiveBytes, readDocumentArchive, writeDocumentArchive } from "../../../../../../../🧰️framework/🔨️modules/🪢️wire-contracts/🟦️.ts";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/🛬️decode/🧪️tests/🧫️fixtures/🔣️.json" with { type: "json" };

const reference = ({ artifactId, artifactKind, standard, subset }) => ({ artifact_id: artifactId, artifact_kind: artifactKind, standard, subset });
const archive = {
  parent_pack: fixture.expected.parentPack,
  parent_spr: fixture.expected.parentSpr,
  members: fixture.expected.members.map(member => ({
    ordinal: member.ordinal,
    reference: reference(member.reference),
    owner: { parent: reference(member.owner.parent), slot: member.owner.slot, child_id: member.owner.childId },
    envelope_pack: member.envelopePack,
  })),
};

test("the archive codec still matches the independent Rust decode fixture", () => {
  const persisted = Uint8Array.from(fixture.wire);
  const channel = [];
  writeDocumentArchive(channel, archive);
  assert.deepEqual(channel, fixture.wire.slice(1));
  assert.deepEqual(encodeDocumentArchiveBytes(archive), persisted);
  assert.equal(documentArchiveEncodedLength(archive), persisted.length);

  const decoded = decodeDocumentArchiveBytes(persisted);
  assert.deepEqual(decoded.members.map(member => member.owner), archive.members.map(member => member.owner));
  assert.deepEqual(encodeDocumentArchiveBytes(decoded), persisted);
  assert.equal(decoded.parent_pack.buffer, persisted.buffer);
  assert.equal(decoded.members[0].envelope_pack.buffer, persisted.buffer);
  const position = [1];
  assert.deepEqual(readDocumentArchive(persisted, position), decoded);
  assert.equal(position[0], persisted.length);
});

test("the archive decoder rejects every malformed row of the Rust fixture", () => {
  for (const wire of fixture.refused) assert.throws(() => decodeDocumentArchiveBytes(Uint8Array.from(wire)));
});

