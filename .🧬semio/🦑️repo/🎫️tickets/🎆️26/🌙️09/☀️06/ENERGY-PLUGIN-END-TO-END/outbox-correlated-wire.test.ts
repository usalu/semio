import { expect, test } from "bun:test";
import Ajv from "ajv";
import { encodeBackboneMessage } from "../../../../../../../🧰️framework/🔨️modules/🛰️backbone/🔀️message/🟦️.ts";
import { encodeDocumentBackboneEnvelopeBatchExact } from "@semio-tech/framework-replication";
import refusalSchema from "./outbox-correlated-refusal.schema.json";
import schema from "./outbox-correlated-send.schema.json";
import { makeCorrelatedSend, encodeCorrelatedSend, decodeCorrelatedSend, encodeCorrelatedRefusal, decodeCorrelatedRefusal, matchesRefusal } from "./outbox-correlated-wire.ts";
import { decodeBackboneWorkerRequest } from "../../../../../../../🧰️framework/🔨️modules/🛰️backbone/🧱️worker-wire/🟦️.ts";
import { handleLocalMsg } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/♻️artifact-lifecycle/🟦️.ts";
import { setWorkerPostTestSink } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧾️document-state/🟦️.ts";

const client = "00000000-0000-4000-8000-000000000001", requestId = "00000000-0000-4000-8000-000000000002";
const validate = new Ajv().compile(schema), validateRefusal = new Ajv().compile(refusalSchema);
test("the real sender wire and worker refusal carry the exact sender request through the detached adapter", async () => {
  const message = encodeBackboneMessage({ kind: "mutations", envelopes: encodeDocumentBackboneEnvelopeBatchExact([{ mutation_id: "edit-0123456789abcdef#0", document_id: "other", actor: "actor", dependencies: [], observed: null, target: [], diff: { schema: "demo/v1", payload: new Uint8Array() }, inverse: { schema: "demo/v1", payload: new Uint8Array() }, timestamp: { actor: 1n, physical_ms: 1n, logical: 0n }, transaction: null, verb: null, line: null }]) });
  const request = { kind: "send" as const, documentId: "document", clientInstanceId: client, requestId, message: { kind: "documentBackbone" as const, message } };
  expect(validate(request)).toBe(true);
  expect(makeCorrelatedSend(request, () => requestId)).toEqual(request);
  expect(() => makeCorrelatedSend(request, () => "bad")).toThrow();
  const wire = encodeCorrelatedSend(request);
  expect(() => decodeBackboneWorkerRequest(wire)).toThrow();
  const received = decodeCorrelatedSend(wire);
  expect(received).toEqual(request);
  const posted: any[] = [];
  setWorkerPostTestSink(value => posted.push(value));
  try { await handleLocalMsg({ config: { documentId: "document", bindings: [] }, openClientInstanceId: client, channel: { postMessage() {} } } as never, received.message); }
  finally { setWorkerPostTestSink(null); }
  expect(posted).toHaveLength(1);
  expect(posted[0].event.kind).toBe("commandOutcome");
  expect(posted[0].event.batchId).toBeLessThan(0);
  expect(posted[0].event.outcome.kind).toBe("rejected");
  const outcome = decodeCorrelatedRefusal(encodeCorrelatedRefusal(received.requestId, posted[0]));
  expect(validateRefusal(outcome)).toBe(true);
  expect(matchesRefusal(request, outcome)).toBe(true);
  expect(matchesRefusal({ ...request, requestId: "00000000-0000-4000-8000-000000000003" }, outcome)).toBe(false);
  expect(matchesRefusal({ ...request, documentId: "other" }, outcome)).toBe(false);
  expect(matchesRefusal({ ...request, clientInstanceId: "00000000-0000-4000-8000-000000000004" }, outcome)).toBe(false);
  expect(matchesRefusal({ ...request, spaceId: "other" }, outcome)).toBe(false);
  expect(validate({ ...request, requestId: "bad" })).toBe(false);
  expect(() => encodeCorrelatedSend({ ...request, requestId: "bad" })).toThrow();
  expect(() => encodeCorrelatedRefusal(requestId, { ...posted[0], event: { ...posted[0].event, batchId: 0 } })).toThrow();
});
