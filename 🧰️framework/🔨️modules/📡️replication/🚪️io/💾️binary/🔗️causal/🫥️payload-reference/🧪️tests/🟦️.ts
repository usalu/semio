/** 🧪️ The shared rows of `🧫️fixtures/🔣️.json` against this implementation and `@noble/hashes`, and an 11 MB edit through both directions. */
import { blake3 } from "@noble/hashes/blake3.js";
import { bytesToHex } from "@noble/hashes/utils.js";
import { describe, expect, test } from "vitest";
import type { ExactWireMutationEnvelope } from "../../../../../🔖️sync-protocol/🟦️.ts";
import fixture from "../🧫️fixtures/🔣️.json";
import {
  payloadReference,
  payloadReferenceBytes,
  payloadReferences,
  referencePayloads,
  REFERENCED_PAYLOAD_SCHEMA_PREFIX,
  restorePayloads,
} from "../🟦️.ts";

const content = (length: number, seed = 0) => Uint8Array.from({ length }, (_, index) => (index * 31 + 7 + seed) % 251);
const envelope = (ordinal: number, diff: Uint8Array, inverse = new Uint8Array(0), schema = "law.scene"): ExactWireMutationEnvelope => ({
  mutation_id: `edit#${ordinal}`,
  document_id: "document",
  actor: "actor",
  dependencies: [],
  observed: null,
  target: [],
  diff: { schema, payload: diff },
  inverse: { schema, payload: inverse },
  timestamp: { actor: 1n, physical_ms: 1n, logical: 0n },
  transaction: null,
  verb: null,
  line: null,
});

describe("referenced payloads", () => {
  test("match the shared rows and the oracle", () => {
    for (const row of fixture.rows) {
      const bytes = content(row.length);
      expect(bytesToHex(blake3(bytes))).toBe(row.hash);
      expect(bytesToHex(payloadReferenceBytes({ hash: row.hash, length: row.length }))).toBe(row.reference);
      const batch = referencePayloads([envelope(0, bytes)], 1 << 20);
      if (row.length >= 1024) expect(bytesToHex(batch.envelopes[0]!.diff.payload)).toBe(row.reference);
      else expect(batch.envelopes[0]!.diff.payload).toBe(bytes);
    }
  });

  test("an 11 MB edit leaves small and returns byte for byte", () => {
    const sent = Array.from({ length: 56 }, (_, index) => envelope(index, content(200_000, index)));
    const batch = referencePayloads(sent, 11_300_000);
    expect(batch.envelopes.reduce((total, row) => total + row.diff.payload.byteLength, 0)).toBe(56 * 40);
    expect(payloadReferences(batch.envelopes).length).toBe(batch.blobs.size);
    expect(batch.envelopes.map((row) => restorePayloads(row, batch.blobs))).toEqual(sent);
  });

  test("a batch under the cut, a small payload and an authority schema stay inline", () => {
    const rows = [envelope(0, content(200_000))];
    expect(referencePayloads(rows, 262_144).envelopes).toBe(rows);
    const mixed = [envelope(0, content(1023)), envelope(1, content(4096), content(4096), "semio.history.transition")];
    expect(referencePayloads(mixed, 1 << 20).envelopes).toEqual(mixed);
  });

  test("wrong, short and missing bytes are refused", () => {
    const [row] = referencePayloads([envelope(0, content(4096))], 1 << 20).envelopes;
    const { hash } = payloadReference(row!, "diff")!;
    expect(row!.diff.schema).toBe(`${REFERENCED_PAYLOAD_SCHEMA_PREFIX}law.scene`);
    expect(() => restorePayloads(row!, new Map([[hash, content(4096, 1)]]))).toThrow("hash");
    expect(() => restorePayloads(row!, new Map([[hash, content(4095)]]))).toThrow("length");
    expect(() => restorePayloads(row!, new Map())).toThrow("length");
    expect(() => payloadReference({ ...row!, diff: { ...row!.diff, payload: content(39) } }, "diff")).toThrow("malformed");
  });
});
