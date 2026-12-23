import { describe, expect, test } from "bun:test";
import { DOCUMENT_ARCHIVE_MAXIMUM_BYTES, decodeDocumentArchiveBytes, encodeDocumentArchiveBytes, BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES } from "../../../../../🔨️modules/🪢️wire-contracts/🟦️.ts";
import { DOCUMENT_BACKBONE_OPERATION_MAXIMUM_PAYLOAD_BYTES } from "../../../../../🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🧮️backbone/🟦️.ts";
import corpus from "./🧫️fixtures/🗄️document-archive-authority/🔣️.json";

describe("document archive authority", () => {
  test("the TypeScript codec accepts the limit and refuses one byte over", () => {
    expect(DOCUMENT_ARCHIVE_MAXIMUM_BYTES).toBe(corpus.maximumArchiveBytes);
    for (const row of corpus.codec) {
      const archive = { parent_pack: Uint8Array.of(7), parent_spr: new Uint8Array(row.historyBytes).fill(3), members: [] };
      if (!row.accepted) {
        expect(() => encodeDocumentArchiveBytes(archive)).toThrow("byte authority");
        continue;
      }
      const bytes = encodeDocumentArchiveBytes(archive);
      expect(bytes.length).toBe(row.archiveBytes);
      expect(Buffer.from(decodeDocumentArchiveBytes(bytes).parent_spr).equals(Buffer.from(archive.parent_spr))).toBe(true);
    }
  });

  test("the hub lane limits are the ones of the corpus", () => {
    expect(BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES).toBe(corpus.backboneMessageMaximumBytes);
    expect(DOCUMENT_BACKBONE_OPERATION_MAXIMUM_PAYLOAD_BYTES).toBe(corpus.backboneOperationMaximumPayloadBytes);
    for (const row of corpus.backbone) expect(row.messageBytes <= corpus.backboneMessageMaximumBytes).toBe(row.accepted);
    for (const row of corpus.operation) expect(row.payloadBytes <= corpus.backboneOperationMaximumPayloadBytes).toBe(row.accepted);
  });

  test("the saved cases fit the archive and the large rasters do not", () => {
    for (const row of corpus.saved) expect(row.edits * (row.forwardBytes + row.inverseBytes)).toBeLessThan(corpus.maximumArchiveBytes);
    expect(corpus.overflow.editBytes).toBeGreaterThanOrEqual(corpus.maximumArchiveBytes);
    for (const row of corpus.rasterPixelBytes) {
      expect(row.width * row.height * 4 * row.layers).toBe(row.bytes);
      expect(row.bytes <= corpus.maximumArchiveBytes).toBe(row.fits);
    }
  });
});
