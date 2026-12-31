/** 📏️ Checks that archive size admission does not read or copy the archive bodies. */
import { expect, test } from "bun:test";
import { Writer } from "protobufjs/minimal";
import { DOCUMENT_ARCHIVE_MAXIMUM_BYTES, DOCUMENT_ARCHIVE_MAXIMUM_MEMBERS, documentArchiveEncodedLength, encodeDocumentArchiveBlob, encodeDocumentArchiveBytes, type DocumentArchivePack } from "@semio-tech/framework/wire-contracts";
import vectors from "./🔣️.json";

for (const row of vectors) {
  test(`measures the framed archive with a ${row.parent_spr_bytes}-byte history`, () => {
    const archive: DocumentArchivePack = {
      parent_pack: new Uint8Array(row.parent_pack_bytes),
      parent_spr: new Uint8Array(row.parent_spr_bytes),
      members: row.members.map(({ envelope_bytes, ...entry }) => ({ ...entry, envelope_pack: new Uint8Array(envelope_bytes) })),
    };
    const extentOnly = new Proxy([] as number[], {
      get(_target, field) {
        if (field === "length") return row.parent_spr_bytes;
        throw new Error("size admission inspected the body");
      },
    });
    expect(documentArchiveEncodedLength({ ...archive, parent_spr: extentOnly })).toBe(encodeDocumentArchiveBytes(archive).length);
    const writer = Writer.create().uint32(1).bytes(archive.parent_pack as Uint8Array).bytes(archive.parent_spr as Uint8Array).uint32(archive.members.length);
    for (const member of archive.members) {
      writer.uint32(member.ordinal);
      for (const value of [member.reference.artifact_id, member.reference.artifact_kind, member.reference.standard, member.reference.subset, member.owner.parent.artifact_id, member.owner.parent.artifact_kind, member.owner.parent.standard, member.owner.parent.subset, member.owner.slot, member.owner.child_id]) writer.string(value);
      writer.bytes(member.envelope_pack as Uint8Array);
    }
    expect(documentArchiveEncodedLength(archive)).toBe(writer.finish().length);
  });
}

test("measures an oversized archive without reading it and refuses to encode it", () => {
  const body = new Proxy([] as number[], { get(_target, field) { if (field === "length") return DOCUMENT_ARCHIVE_MAXIMUM_BYTES; throw new Error("body was read"); } });
  const tooLarge: DocumentArchivePack = { parent_pack: [], parent_spr: body, members: [] };
  const overhead = Writer.create().uint32(1).uint32(0).uint32(DOCUMENT_ARCHIVE_MAXIMUM_BYTES).uint32(0).finish().length;
  expect(documentArchiveEncodedLength(tooLarge)).toBe(DOCUMENT_ARCHIVE_MAXIMUM_BYTES + overhead);
  expect(() => encodeDocumentArchiveBytes(tooLarge)).toThrow("fixed byte authority");
  expect(() => encodeDocumentArchiveBlob(tooLarge)).toThrow("fixed byte authority");
  const tooMany: DocumentArchivePack = { parent_pack: [], parent_spr: [], members: new Array(DOCUMENT_ARCHIVE_MAXIMUM_MEMBERS + 1) };
  expect(() => documentArchiveEncodedLength(tooMany)).toThrow("1024-member authority");
  expect(() => encodeDocumentArchiveBytes(tooMany)).toThrow("1024-member authority");
  expect(() => encodeDocumentArchiveBlob(tooMany)).toThrow("1024-member authority");
});
