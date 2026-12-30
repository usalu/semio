import { test, expect } from "bun:test";
import Ajv from "ajv";
import { DOCUMENT_ARCHIVE_MAXIMUM_BYTES as maximum, DOCUMENT_ARCHIVE_MEMBER_MAXIMUM_BYTES as memberMaximum, documentArchiveEncodedLength, encodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import { validateArchiveSizeV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔒️identity-document-ports/📦️archive-size/🟦️.ts";
import fixture from "./archive-size-cases.json" with { type: "json" };

test("archive load admits only bounded encoded documents and members", () => {
  const oracle = new Ajv().compile({ type: "object", required: ["bytes", "largestMember"], properties: { bytes: { type: "integer", maximum }, largestMember: { type: "integer", maximum: memberMaximum } } });
  const buffer = new Uint8Array(memberMaximum + 1);
  const member = (length: number, ordinal: number) => ({ ordinal, reference: { artifact_id: "a", artifact_kind: "b", standard: "c", subset: "d" }, owner: { parent: { artifact_id: "e", artifact_kind: "f", standard: "g", subset: "h" }, slot: "i", child_id: "a" }, envelope_pack: buffer.subarray(0, length) });
  const base = { parent_pack: new Uint8Array(0), parent_spr: new Uint8Array(0), members: [] as ReturnType<typeof member>[] };
  const small = { ...base, parent_pack: new Uint8Array([1, 2]), members: [member(3, 0)] };
  expect(documentArchiveEncodedLength(small)).toBe(encodeDocumentArchiveBytes(small).length);
  const many = Array.from({ length: 31 }, (_, i) => member(memberMaximum, i));
  const sizeAt = (length: number) => documentArchiveEncodedLength({ ...base, parent_spr: buffer.subarray(0, length), members: many });
  let low = 0, high = memberMaximum;
  while (low < high) { const mid = Math.ceil((low + high) / 2); if (sizeAt(mid) <= maximum) low = mid; else high = mid - 1; }
  expect(sizeAt(low)).toBe(maximum);
  expect(sizeAt(low + 1)).toBe(maximum + 1);
  for (const row of fixture.cases) {
    const archive = row.kind === "small" ? small : row.kind === "member-over" ? { ...base, members: [member(memberMaximum + 1, 0)] } : { ...base, members: many, parent_spr: buffer.subarray(0, low + (row.kind === "document-over" ? 1 : 0)) };
    const bytes = documentArchiveEncodedLength(archive);
    const largestMember = Math.max(0, ...archive.members.map(value => value.envelope_pack.length));
    expect(oracle({ bytes, largestMember })).toBe(row.allowed);
    if (row.allowed) expect(() => validateArchiveSizeV1(archive)).not.toThrow();
    else expect(() => validateArchiveSizeV1(archive)).toThrow();
  }
});
