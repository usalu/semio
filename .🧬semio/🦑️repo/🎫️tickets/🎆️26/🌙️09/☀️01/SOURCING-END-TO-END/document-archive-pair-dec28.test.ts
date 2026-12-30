import { expect, test } from "bun:test";
import protobuf from "protobufjs/minimal";
import { DOCUMENT_ARCHIVE_MAXIMUM_BYTES, encodeDocumentArchiveBytes, type ArchiveBytes } from "@semio-tech/framework/wire-contracts";
import { documentArchivePairV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔒️identity-document-ports/📦️archive-pair/🟦️.ts";
import { validateArchiveSizeV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔒️identity-document-ports/📦️archive-size/🟦️.ts";
import fixture from "./document-archive-pair-dec28.json";

test("the archive pair preserves the admitted bytes and the canonical archive framing", () => {
  const pack = Uint8Array.from(fixture.pack), spr = Uint8Array.from(fixture.spr);
  const bytes = protobuf.Writer.create().uint32(fixture.version).bytes(pack).bytes(spr).uint32(0).finish();
  expect([...bytes]).toEqual(fixture.expectedArchive);
  const paired = documentArchivePairV1(pack, spr);
  pack.fill(0); spr.fill(0);
  expect([...encodeDocumentArchiveBytes(paired)]).toEqual(fixture.expectedArchive);
  expect([...encodeDocumentArchiveBytes(documentArchivePairV1(bytes, new Uint8Array()))]).toEqual(fixture.expectedArchive);
  expect(() => documentArchivePairV1(bytes.subarray(0, -1), new Uint8Array())).toThrow();
});

test("the admission bound includes archive framing without reading payload bytes", () => {
  const bytes = new Proxy([] as readonly number[], {
    get(_target, key) {
      if (key === "length") return DOCUMENT_ARCHIVE_MAXIMUM_BYTES;
      throw new Error("archive body must not be accessed");
    },
  }) as ArchiveBytes;
  expect(() => validateArchiveSizeV1({ parent_pack: bytes, parent_spr: [], members: [] })).toThrow("document-backbone.archive-capacity");
});
