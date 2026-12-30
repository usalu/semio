/** 📮️ Verifies the worker receives the encoded request through a transferable backing. */
import { expect, test } from "bun:test";
import { decodeBackboneWorkerRequest, postBackboneWorkerRequest } from "../../🟦️.ts";
import fixture from "./📋️.json" with { type: "json" };
import type { BackboneWorkerRequest } from "../../../📨️worker-messages/🟦️.ts";

test("📮️ transfers a fresh encoded wire and preserves the request for repetition", () => {
  const request = fixture.request as BackboneWorkerRequest;
  const received: Uint8Array[] = [];
  for (let i = 0; i < fixture.repetitions; i++) {
    let sent: Uint8Array | undefined;
    postBackboneWorkerRequest({ postMessage: (posted, transfer) => { sent = posted.wire; received.push(structuredClone(posted, { transfer }).wire); } }, request);
    expect(sent!.byteLength).toBe(fixture.sentBytesAfterTransfer);
  }
  for (const wire of received) expect(decodeBackboneWorkerRequest(wire)).toEqual(request);
});
