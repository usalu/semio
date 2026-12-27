import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import type { ExactWireMutationEnvelope } from "../../../../../../../../../../../../../🧰️framework/🔨️modules/📡️replication/📦️packages/🟦️typescript/🟦️.ts";
import { decodeAtomicDocumentBackboneBatch, decodeDocumentBackboneEnvelopeBatchExact, decodeLocalDocumentBackboneBatch, isShareableOperation, encodeDocumentBackboneEnvelopeBatchExact } from "../../../../../../../../../../../../../🧰️framework/🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🧮️backbone/🟦️.ts";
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

/** 🧮️ The least bytes one image operation can take: the original file itself. */
const imageBytes = fixture.image.sourceBytes;
const paste = Array.from({ length: fixture.paste.layers }, (_, index) => row(index, fixture.paste.fillerPayloadBytes));

test("the image lower bound agrees with an independent engine, exceeds the atomic ceiling and fits one edit", () => {
  const db = new Database(":memory:");
  try {
    const counted = db.query("SELECT length(zeroblob(?1)) AS bytes").get(fixture.image.sourceBytes) as { bytes: number };
    expect(counted.bytes).toBe(imageBytes);
    expect(imageBytes).toBe(3_145_728);
    expect(imageBytes).toBeGreaterThan(fixture.atomicMaximumBytes);
    expect(imageBytes).toBeLessThan(fixture.batchMaximumBytes);
  } finally {
    db.close();
  }
});

test("a large image row stays on this device: the worker port carries it, the shared and atomic decoders refuse it", () => {
  const batch = encodeDocumentBackboneEnvelopeBatchExact([row(0, imageBytes)]);
  expect(encodeBackboneMessage({ kind: "mutations", envelopes: batch }).length).toBeGreaterThan(imageBytes);
  expect(decodeLocalDocumentBackboneBatch(batch)).toHaveLength(1);
  expect(isShareableOperation(decodeLocalDocumentBackboneBatch(batch)[0]!)).toBe(false);
  expect(() => decodeDocumentBackboneEnvelopeBatchExact(batch)).toThrow("payload-bytes");
  expect(() => decodeAtomicDocumentBackboneBatch(batch)).toThrow("batch-bytes");
});

test("a row past the bytes of one edit is refused before it is published", () => {
  expect(() => encodeBackboneMessage({ kind: "mutations", envelopes: encodeDocumentBackboneEnvelopeBatchExact([row(0, fixture.batchMaximumBytes)]) })).toThrow(/byte limit|batch-bytes|payload-bytes/);
});

test("the atomic lane keeps the 262144 byte bound on every single row", () => {
  const batch = encodeDocumentBackboneEnvelopeBatchExact([row(0, fixture.envelopeRowPayloadMaximumBytes + 1)]);
  expect(batch.length).toBeLessThan(fixture.atomicMaximumBytes);
  expect(() => decodeAtomicDocumentBackboneBatch(batch)).toThrow("payload-bytes");
});

test("a thousand row paste passes the ordinary lane and fits the atomic batch", () => {
  const batch = encodeDocumentBackboneEnvelopeBatchExact(paste);
  expect(batch.length).toBeLessThan(fixture.batchMaximumBytes);
  expect(batch.length).toBeLessThan(fixture.atomicMaximumBytes);
  expect(parseDocumentBackboneTransportMessage(encodeBackboneMessage({ kind: "mutations", envelopes: batch })).kind).toBe("batch");
  expect(decodeDocumentBackboneEnvelopeBatchExact(batch)).toHaveLength(fixture.paste.layers);
  expect(decodeAtomicDocumentBackboneBatch(batch)).toHaveLength(fixture.paste.layers);
});

test("a small gesture crosses the same worker admission", () => {
  const message = encodeBackboneMessage({ kind: "mutations", envelopes: encodeDocumentBackboneEnvelopeBatchExact([row(0, 64)]) });
  expect(parseDocumentBackboneTransportMessage(message).kind).toBe("batch");
});
