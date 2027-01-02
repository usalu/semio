import { expect, test } from "bun:test";
import Ajv from "ajv";
import law from "./committed-retry.json" with { type: "json" };
import schema from "./committed-retry-schema.json" with { type: "json" };
import { settleCommittedEnvelopes } from "../🟦️.ts";
import { outgoing } from "../../📦️atomic-hub-group/🚿️queue/🟦️.ts";
import { newArtifactState } from "../../♻️artifact-lifecycle/🟦️.ts";
import { setWorkerPostTestSink } from "../../🧾️document-state/🟦️.ts";
import { IndexedDbDouble } from "../../🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";
import { durableOutbox, OUTBOX_DATABASE_NAME, OUTBOX_STORE } from "../../📮️hub-outbox/🗄️durable/🟦️.ts";
import { bindDurableOutbox } from "../../📮️hub-outbox/🟦️.ts";

test("committed echo retains ordinary and atomic custody if release refuses", async () => {
  expect(new Ajv().validate(schema, law)).toBe(true);
  const local = new IndexedDbDouble();
  const writer = durableOutbox({ factory: local.factory }).writer({ user: "echo", document: "document" });
  const state = newArtifactState({ documentId: "document", actor: "actor", schema: "fixture", bindings: [] } as never, "document", { postMessage() {} } as never);
  const ids = [law.ordinary, law.queued, ...law.groups.flat()];
  const refs = new Map(ids.map(id => [id, { id: "local-" + id } as never]));
  const groups = law.groups.map((ids, index) => ({ editId: "group-" + index, rows: ids.map(id => refs.get(id)!), parts: [] }));
  const flight = { id: law.batchId, socket: {} as WebSocket };
  const slot = { assembly: null, queue: [...groups], heldBytes: 0, heldMessages: 0, flight, retry: null, refused: false };
  const events: unknown[] = [];
  setWorkerPostTestSink(value => events.push(value)); bindDurableOutbox(state, writer); outgoing.set(state, slot);
  try {
    writer.append(ids.map(id => ({ id, dependencies: [], payload: {} }))); await writer.settled();
    for (const id of ids) state.exactLocalEnvelopes.set(refs.get(id)!, { envelope: { mutation_id: id }, bytes: id === law.ordinary ? law.bytes : 0, messages: id === law.ordinary ? law.messages : 0 } as never);
    state.pendingMutations = ids.map(id => refs.get(id)!);
    state.outbox = [refs.get(law.queued)!]; state.pendingBatches.set(law.batchId, [refs.get(law.ordinary)!]);
    state.pendingDocumentBackboneBytes = 0; state.pendingDocumentBackboneMessages = law.messages;
    expect(() => settleCommittedEnvelopes(state, law.committed)).toThrow();
    await writer.settled();
    expect(state.pendingBatches.get(law.batchId)).toEqual([refs.get(law.ordinary)!]);
    expect(state.outbox).toEqual([refs.get(law.queued)!]); expect(slot.queue).toEqual(groups); expect(slot.flight).toBe(flight);
    expect(state.pendingMutations).toEqual(ids.map(id => refs.get(id)!));
    expect(local.rows(OUTBOX_DATABASE_NAME, OUTBOX_STORE).map(row => row.id)).toEqual(ids); expect(events).toEqual([]);
    state.pendingDocumentBackboneBytes = law.bytes;
    settleCommittedEnvelopes(state, law.committed); await writer.settled();
    expect(state.pendingBatches.size).toBe(0); expect(state.outbox).toEqual([]); expect(slot.queue).toEqual([groups[1]]);
    expect(slot.flight).toBeNull(); expect(state.pendingMutations).toEqual(law.remaining.map(id => refs.get(id)!));
    expect(local.rows(OUTBOX_DATABASE_NAME, OUTBOX_STORE).map(row => row.id)).toEqual(law.remaining);
  } finally { setWorkerPostTestSink(null); await writer.close(); }
});
