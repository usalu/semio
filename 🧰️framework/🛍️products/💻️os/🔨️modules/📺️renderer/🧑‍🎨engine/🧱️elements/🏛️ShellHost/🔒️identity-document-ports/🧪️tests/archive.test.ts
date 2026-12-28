import { expect, test } from "bun:test";
import { DOCUMENT_ARCHIVE_MAXIMUM_BYTES, documentArchiveEncodedLength, encodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import { documentArchivePairV1 } from "../📦️archive-pair/🟦️.ts";
import { validateArchiveSizeV1 } from "../📦️archive-size/🟦️.ts";
import fixture from "./archive.json";

test("pairs and encoded archives retain their exact parent and members", () => {
  const pair = documentArchivePairV1(Uint8Array.from(fixture.pack), Uint8Array.from(fixture.spr));
  expect(Buffer.from(pair.parent_pack)).toEqual(Buffer.from(fixture.pack));
  expect(Buffer.from(pair.parent_spr)).toEqual(Buffer.from(fixture.spr));
  expect(pair.members).toEqual(fixture.members);
  const encoded = encodeDocumentArchiveBytes(pair);
  const restored = documentArchivePairV1(encoded, new Uint8Array());
  expect(Buffer.from(restored.parent_pack)).toEqual(Buffer.from(fixture.pack));
  expect(Buffer.from(restored.parent_spr)).toEqual(Buffer.from(fixture.spr));
  expect(restored.members).toEqual(fixture.members);
  expect(() => documentArchivePairV1(new Uint8Array([0]), new Uint8Array())).toThrow();
});

test("archive size admission measures encoded headers and refuses overflow", () => {
  const archive = documentArchivePairV1(Uint8Array.from(fixture.pack), Uint8Array.from(fixture.spr));
  expect(documentArchiveEncodedLength(archive)).toBe(Buffer.from(encodeDocumentArchiveBytes(archive)).length);
  expect(() => validateArchiveSizeV1(archive)).not.toThrow();
  const huge = { ...archive, parent_pack: { length: DOCUMENT_ARCHIVE_MAXIMUM_BYTES } as unknown as Uint8Array };
  expect(() => validateArchiveSizeV1(huge)).toThrow("document-backbone.archive-capacity");
});
