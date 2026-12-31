/** 🧪️ Checks immutable paged Blob encoding against both canonical bytes and protobufjs. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { Writer } from "protobufjs/minimal";
import { encodeDocumentArchiveBlob, encodeDocumentArchiveBytes, type DocumentArchivePack } from "../../📦️archive/🟦️.ts";
import vectors from "./🧫️blob-pages.json";
import schema from "./🧫️blob-pages.schema.json";

test("the neutral Blob page fixture matches its schema", () => {
  const valid = new Ajv({ allErrors: true }).compile(schema);
  expect(valid(vectors)).toBe(true);
});

for (const row of vectors) test(`immutable paged archive: ${row.name}`, async () => {
  const backing = Uint8Array.from({ length: row.packBytes + 9 }, (_, index) => index % 251);
  const pack = backing.subarray(5, 5 + row.packBytes);
  const spr = Array.from({ length: row.sprBytes }, (_, index) => (index * 7) % 253);
  const body = Uint8Array.from([1, 2, 3, 4]);
  const ref = { artifact_id: "🔬️labor", artifact_kind: "mesh", standard: "1", subset: "*" };
  const archive: DocumentArchivePack = { parent_pack: pack, parent_spr: spr, members: row.member ? [{ ordinal: 128, reference: ref, owner: { parent: ref, slot: "brücke", child_id: "mesh" }, envelope_pack: body }] : [] };
  const canonical = encodeDocumentArchiveBytes(archive), blob = encodeDocumentArchiveBlob(archive);
  const writer = Writer.create().uint32(1).bytes(pack).bytes(Uint8Array.from(spr)).uint32(archive.members.length);
  for (const entry of archive.members) {
    writer.uint32(entry.ordinal);
    for (const value of [entry.reference.artifact_id, entry.reference.artifact_kind, entry.reference.standard, entry.reference.subset, entry.owner.parent.artifact_id, entry.owner.parent.artifact_kind, entry.owner.parent.standard, entry.owner.parent.subset, entry.owner.slot, entry.owner.child_id]) writer.string(value);
    writer.bytes(Uint8Array.from(entry.envelope_pack));
  }
  expect(canonical).toEqual(writer.finish());
  expect(blob.size).toBe(canonical.length);
  pack.fill(255); spr.fill(254); body.fill(253); ref.artifact_id = "changed";
  const parts: Uint8Array[] = [];
  for (let offset = 0; offset < blob.size; offset += row.pageBytes) parts.push(new Uint8Array(await blob.slice(offset, offset + row.pageBytes).arrayBuffer()));
  expect(new Uint8Array(await new Blob(parts as BlobPart[]).arrayBuffer())).toEqual(canonical);
});
