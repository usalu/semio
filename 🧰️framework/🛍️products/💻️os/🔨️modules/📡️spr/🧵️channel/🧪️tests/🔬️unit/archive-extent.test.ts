import { expect, test } from "bun:test";
import { Writer } from "protobufjs/minimal";
import { semioSchemaAjvV1 } from "@semio-tech/framework/schema/oracles/validator";
import law from "./archive-extent.json" with { type: "json" };
import schema from "./archive-extent.schema.json" with { type: "json" };
import stream from "./archive-stream.json" with { type: "json" };
import streamSchema from "./archive-stream.schema.json" with { type: "json" };
import {
  createDocumentArchiveEncoderV1, decodeDocumentArchiveBytes, DOCUMENT_ARCHIVE_MAXIMUM_BYTES, documentArchiveEncodedLength,
  encodeDocumentArchiveBytes, type DocumentArchivePack,
} from "@semio-tech/framework/wire-contracts";
test("archive framing extent matches independent protobuf varints", () => {
  expect(semioSchemaAjvV1({ strict: true }).validate(schema, law)).toBe(true);
  for (const row of law.cases) {
    const writer = Writer.create().uint32(1).bytes(new Uint8Array(row.packBytes)).bytes(new Uint8Array(row.sprBytes)).uint32(row.members.length);
    for (const member of row.members) {
      writer.uint32(member.ordinal);
      for (const label of member.labels) writer.string(label);
      writer.bytes(new Uint8Array(member.envelopeBytes));
    }
    const bytes = writer.finish();
    expect(bytes.length).toBe(row.expectedBytes);
    const archive = decodeDocumentArchiveBytes(bytes);
    expect(documentArchiveEncodedLength(archive)).toBe(row.expectedBytes);
    expect(encodeDocumentArchiveBytes(archive)).toEqual(new Uint8Array(bytes));
  }
});

test("a bounded archive cursor matches the same producer and independent writer used by the Rust fixture", () => {
  expect(semioSchemaAjvV1({ strict: true }).validate(streamSchema, stream)).toBe(true);
  const writer = Writer.create().uint32(stream.version).bytes(stream.parentPack).bytes(stream.parentSpr).uint32(stream.members.length);
  for (const member of stream.members) {
    writer.uint32(member.ordinal);
    for (const label of member.labels) writer.string(label);
    writer.bytes(member.envelope);
  }
  const bytes = writer.finish();
  expect(Buffer.from(bytes).toString("hex")).toBe(stream.expectedHex);
  const archive = decodeDocumentArchiveBytes(bytes);
  expect(documentArchiveEncodedLength(archive)).toBe(bytes.length);
  expect(encodeDocumentArchiveBytes(archive)).toEqual(new Uint8Array(bytes));
  const authored: DocumentArchivePack = {
    parent_pack: stream.parentPack,
    parent_spr: stream.parentSpr,
    members: archive.members.map((member, index) => ({ ...member, envelope_pack: stream.members[index]!.envelope })),
  };
  for (const [index, budget] of [...stream.budgets, 3, 5, 64].entries()) {
    const cursor = createDocumentArchiveEncoderV1(index % 2 === 0 ? archive : authored);
    expect(cursor.length).toBe(bytes.length);
    expect(cursor.write(new Uint8Array(0))).toBe(0);
    const observed = new Uint8Array(bytes.length);
    for (let offset = 0; offset < cursor.length;) {
      const page = new Uint8Array(budget).fill(0xff);
      const written = cursor.write(page);
      expect(written).toBe(Math.min(budget, bytes.length - offset));
      expect(page.subarray(written).every(byte => byte === 0xff)).toBe(true);
      observed.set(page.subarray(0, written), offset);
      offset += written;
    }
    expect(cursor.write(new Uint8Array(1))).toBe(0);
    expect(observed).toEqual(new Uint8Array(bytes));
  }
});

test("the cursor refuses malformed ordinals and oversized archives before returning a page", () => {
  const valid = decodeDocumentArchiveBytes(Uint8Array.from(Buffer.from(stream.expectedHex, "hex")));
  const member = valid.members[0]!;
  for (const ordinal of [-1, 0.5, Infinity, Number.MAX_SAFE_INTEGER + 1]) {
    const archive: DocumentArchivePack = { ...valid, members: [{ ...member, ordinal }] };
    expect(() => createDocumentArchiveEncoderV1(archive)).toThrow("ordinal");
  }
  expect(() => createDocumentArchiveEncoderV1({ ...valid, members: Array.from({ length: 1025 }, () => member) })).toThrow("authority");
  const huge = new Uint8Array(DOCUMENT_ARCHIVE_MAXIMUM_BYTES);
  expect(() => createDocumentArchiveEncoderV1({ ...valid, parent_spr: huge })).toThrow("authority");
});
