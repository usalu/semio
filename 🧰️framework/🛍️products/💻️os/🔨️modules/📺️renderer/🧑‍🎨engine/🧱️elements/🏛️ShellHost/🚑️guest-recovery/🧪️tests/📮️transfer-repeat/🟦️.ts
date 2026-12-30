/** 📮️ A save posted by transfer leaves the edit whole: after storage refused it or its worker restarted, the same edit is
 * posted again with every byte. Checked against the platform's structured clone, which empties what it transfers. */
import { expect, test } from "bun:test";
import { encodeBackboneMessage } from "../../../../../../../../../../🔨️modules/🛰️backbone/🔀️message/🟦️.ts";
import { encodeDocumentBackboneEnvelopeBatchExact } from "../../../../../../../../../../🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🧮️backbone/🟦️.ts";
import { decodeBackboneWorkerRequest, postBackboneWorkerRequest } from "../../../../../../../../../../🔨️modules/🛰️backbone/🧱️worker-wire/🟦️.ts";
import { GuestUnwrittenEditsV1 } from "../../🟦️.ts";

test("📮️ a refused or lost save repeats with the full content", () => {
  const payload = Uint8Array.from({ length: 1 << 20 }, (_, index) => index % 251);
  const envelopes = encodeDocumentBackboneEnvelopeBatchExact([{ mutation_id: "edit", document_id: "d", actor: "a", dependencies: [], observed: null, target: [], diff: { schema: "s", payload }, inverse: { schema: "s", payload: new Uint8Array() }, timestamp: { actor: 1n, physical_ms: 1n, logical: 1n }, transaction: null, verb: null, line: null }]);
  const message = encodeBackboneMessage({ kind: "mutations", envelopes });
  const whole = Uint8Array.from(message);
  const unwritten = new GuestUnwrittenEditsV1();
  unwritten.sent(message);
  const arrived: Uint8Array[] = [], posted: Uint8Array[] = [];
  const worker = { postMessage: (data: { wire: Uint8Array }, transfer: ArrayBuffer[]) => { posted.push(data.wire); arrived.push(structuredClone(data, { transfer }).wire); } };
  const save = (edit: Uint8Array) => postBackboneWorkerRequest(worker, { kind: "send", documentId: "d", clientInstanceId: "00000000-0000-4000-8000-000000000001", message: { kind: "documentBackbone", message: edit } });
  save(message);
  expect(posted[0]!.byteLength).toBe(0);
  expect(message).toEqual(whole);
  unwritten.written(["another"]);
  save(message);
  for (const edit of unwritten.messages()) save(edit);
  expect(arrived.length).toBe(3);
  for (const wire of arrived) {
    const request = decodeBackboneWorkerRequest(wire);
    if (request.kind !== "send" || request.message.kind !== "documentBackbone") throw new Error("not a save");
    expect(Buffer.from(request.message.message).equals(Buffer.from(whole))).toBe(true);
  }
});
