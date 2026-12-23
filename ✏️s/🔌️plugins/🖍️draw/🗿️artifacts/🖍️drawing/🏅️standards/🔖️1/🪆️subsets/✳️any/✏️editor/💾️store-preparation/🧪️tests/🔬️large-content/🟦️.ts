import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import type { ExactWireMutationEnvelope } from "../../../../../../../../../../../../../🧰️framework/🔨️modules/📡️replication/📦️packages/🟦️typescript/🟦️.ts";
import { decodeAtomicDocumentBackboneBatch, decodeDocumentBackboneEnvelopeBatchExact, encodeDocumentBackboneEnvelopeBatchExact } from "../../../../../../../../../../../../../🧰️framework/🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🧮️backbone/🟦️.ts";
import { encodeBackboneMessage, parseDocumentBackboneTransportMessage } from "../../../../../../../../../../../../../🧰️framework/🔨️modules/🛰️backbone/🔀️message/🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };

const row = (index: number, payloadBytes: number): ExactWireMutationEnvelope => ({
  mutation_id: `edit#${index}`,
  document_id: fixture.documentId,
  actor: fixture.actor,
  dependencies: index === 0 ? [] : [`edit#${index - 1}`],
  observed: null,
  target: [],
  diff: { schema: fixture.schema, payload: new Uint8Array(payloadBytes) },
  inverse: { schema: fixture.schema, payload: new Uint8Array(0) },
  timestamp: { actor: 7n, physical_ms: 9n, logical: BigInt(index) },
  transaction: { id: "gesture", tool: fixture.image.tool },
  verb: "paste",
  line: "main",
});

/** 🧮️ The least bytes the Rust codec can spend on one image: a list tag, a count and four varints per pixel. */
const imageBytes = fixture.image.width * fixture.image.height * fixture.image.minimumEncodedBytesPerPixel;
const paste = Array.from({ length: fixture.paste.layers }, (_, index) => row(index, fixture.paste.fillerPayloadBytes));

test("the image lower bound agrees with an independent engine and exceeds both ceilings", () => {
  const db = new Database(":memory:");
  try {
    const counted = db.query("SELECT ?1 * ?2 * ?3 AS bytes").get(fixture.image.width, fixture.image.height, fixture.image.minimumEncodedBytesPerPixel) as { bytes: number };
    expect(counted.bytes).toBe(imageBytes);
    expect(imageBytes).toBe(4_718_592);
    expect(imageBytes).toBeGreaterThan(fixture.atomicMaximumBytes);
  } finally {
    db.close();
  }
});

test("a 1024x768 image row is refused by the worker port, the ordinary decoder and the atomic decoder", () => {
  const batch = encodeDocumentBackboneEnvelopeBatchExact([row(0, imageBytes)]);
  expect(() => encodeBackboneMessage({ kind: "mutations", envelopes: batch })).toThrow("byte limit");
  expect(() => decodeDocumentBackboneEnvelopeBatchExact(batch)).toThrow("batch-bytes");
  expect(() => decodeAtomicDocumentBackboneBatch(batch)).toThrow("batch-bytes");
});

test("the atomic lane keeps the 262144 byte bound on every single row", () => {
  const batch = encodeDocumentBackboneEnvelopeBatchExact([row(0, fixture.envelopeRowPayloadMaximumBytes + 1)]);
  expect(batch.length).toBeLessThan(fixture.atomicMaximumBytes);
  expect(() => decodeAtomicDocumentBackboneBatch(batch)).toThrow("payload-bytes");
});

test("a thousand row paste exceeds the ordinary batch and fits the atomic batch", () => {
  const batch = encodeDocumentBackboneEnvelopeBatchExact(paste);
  expect(batch.length).toBeGreaterThan(fixture.batchMaximumBytes);
  expect(batch.length).toBeLessThan(fixture.atomicMaximumBytes);
  expect(() => encodeBackboneMessage({ kind: "mutations", envelopes: batch })).toThrow("byte limit");
  expect(() => decodeDocumentBackboneEnvelopeBatchExact(batch)).toThrow("batch-bytes");
  expect(decodeAtomicDocumentBackboneBatch(batch)).toHaveLength(fixture.paste.layers);
});

test("a small gesture crosses the same worker admission", () => {
  const message = encodeBackboneMessage({ kind: "mutations", envelopes: encodeDocumentBackboneEnvelopeBatchExact([row(0, 64)]) });
  expect(parseDocumentBackboneTransportMessage(message).kind).toBe("batch");
});
