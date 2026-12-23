/** 🧵️ An 11 MB edit crosses the backbone codec and both directions of the worker wire whole, carried as bytes. */
import { describe, expect, test } from "vitest";
import { encodeDocumentBackboneEnvelopeBatchExact } from "../../../../../../../../🔨️modules/📡️replication/🟦️.ts";
import { encodeBackboneMessage, parseDocumentBackboneMessage } from "../../../../../../../../🔨️modules/🛰️backbone/🔀️message/🟦️.ts";
import { decodeBackboneWorkerRequest, decodeBackboneWorkerResponse, encodeBackboneWorkerRequest, encodeBackboneWorkerResponse } from "../../../../../../../../🔨️modules/🛰️backbone/🧱️worker-wire/🟦️.ts";

describe("large edits on the worker wire", () => {
  test("56 rows of 200 kB arrive unchanged", () => {
    const rows = Array.from({ length: 56 }, (_, index) => ({
      mutation_id: `edit#${index}`,
      document_id: "document",
      actor: "actor",
      dependencies: [],
      observed: null,
      target: [],
      diff: { schema: "law.scene", payload: new Uint8Array(200_000).fill(index) },
      inverse: { schema: "law.scene", payload: new Uint8Array(0) },
      timestamp: { actor: 1n, physical_ms: 1n, logical: 0n },
      transaction: null,
      verb: null,
      line: null,
    }));
    const message = encodeBackboneMessage({ kind: "mutations", envelopes: encodeDocumentBackboneEnvelopeBatchExact(rows) });
    expect(message.byteLength).toBeGreaterThan(11_000_000);
    expect(parseDocumentBackboneMessage(message).envelopes.length).toBe(56);
    const clientInstanceId = "12345678-1234-4123-8123-123456789abc";
    const request = encodeBackboneWorkerRequest({ kind: "send", documentId: "document", clientInstanceId, message: { kind: "documentBackbone", message } });
    expect(request.byteLength).toBeLessThan(message.byteLength + 1024);
    const sent = decodeBackboneWorkerRequest(request) as { message: { message: Uint8Array } };
    expect(Buffer.from(sent.message.message).equals(Buffer.from(message))).toBe(true);
    const response = encodeBackboneWorkerResponse({ kind: "event", documentId: "document", clientInstanceId, event: { kind: "documentBackbone", message } });
    const received = decodeBackboneWorkerResponse(response) as { event: { message: Uint8Array } };
    expect(Buffer.from(received.event.message).equals(Buffer.from(message))).toBe(true);
  });
});
