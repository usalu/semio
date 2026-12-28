import { expect, test } from "bun:test";
import iconv from "iconv-lite";
import { DOCUMENT_ARCHIVE_MEMBER_MAXIMUM_BYTES, encodeDocumentArchiveBytes, type DocumentArchivePack } from "@semio-tech/framework/wire-contracts";
import { archiveExcessV1, encodedArchiveExcessV1, encodeSavableArchiveV1 } from "../🧮️archive.ts";
import cases from "./cases.json" with { type: "json" };

const varintLength = (value: number) => Math.max(1, Math.ceil(Math.log2(value + 1) / 7));

test.each(cases)("$id", (row) => {
  const members: DocumentArchivePack["members"] = row.member ? [{
    ordinal: row.member.ordinal,
    reference: row.member.reference,
    owner: row.member.owner,
    envelope_pack: new Uint8Array(row.member.bytes),
  }] : [];
  const archive = { parent_pack: new Uint8Array(row.packBytes), parent_spr: new Uint8Array(row.sprBytes), members };
  const encoded = encodeDocumentArchiveBytes(archive);
  const fields = [row.packBytes, row.sprBytes];
  let ordinalBytes = 0;
  if (row.member) {
    const { reference, owner, ordinal, bytes } = row.member;
    const metadata = [...Object.values(reference), ...Object.values(owner.parent), owner.slot, owner.child_id];
    fields.push(...metadata.map((text) => iconv.encode(text, "UTF-8").length), bytes);
    ordinalBytes = varintLength(ordinal);
  }
  const exactLength = 1 + varintLength(members.length) + ordinalBytes + fields.reduce((size, length) => size + varintLength(length) + length, 0);
  expect(encoded.byteLength).toBe(exactLength);
  const maximum = exactLength + row.headroom;
  const expected = row.expected ? { part: "document", bytes: exactLength, maximumBytes: maximum } : null;
  const original = Uint8Array.prototype.set;
  Uint8Array.prototype.set = function (data, offset) {
    if (data.length >= 100) throw Error("Read-only archive check copied the payload");
    return original.call(this, data, offset);
  };
  try {
    expect(archiveExcessV1(archive, maximum)).toEqual(expected);
    expect(encodedArchiveExcessV1(encoded, maximum)).toEqual(expected);
  } finally {
    Uint8Array.prototype.set = original;
  }
  expect(encodeSavableArchiveV1(archive, maximum)).toEqual(row.expected ? null : encoded);
});

test("member authority still applies to an encoded archive", () => {
  const { reference, owner, ordinal } = cases.find((row) => row.member)!.member!;
  const bytes = DOCUMENT_ARCHIVE_MEMBER_MAXIMUM_BYTES + 1;
  const archive = { parent_pack: [], parent_spr: [], members: [{ ordinal, reference, owner, envelope_pack: new Uint8Array(bytes) }] };
  const encoded = encodeDocumentArchiveBytes(archive);
  const expected = { part: "member", bytes, maximumBytes: DOCUMENT_ARCHIVE_MEMBER_MAXIMUM_BYTES };
  expect(archiveExcessV1(archive, encoded.length)).toEqual(expected);
  expect(encodedArchiveExcessV1(encoded, encoded.length)).toEqual(expected);
  expect(encodeSavableArchiveV1(archive, encoded.length)).toBeNull();
});
