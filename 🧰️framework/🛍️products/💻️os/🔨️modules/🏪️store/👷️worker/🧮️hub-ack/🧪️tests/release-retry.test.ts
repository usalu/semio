import { expect, test } from "bun:test";
import Ajv from "ajv";
import law from "./release-retry.json" with { type: "json" };
import schema from "./release-retry-schema.json" with { type: "json" };
import { handleAck } from "../🟦️.ts";
import { newArtifactState } from "../../♻️artifact-lifecycle/🟦️.ts";
import { setWorkerPostTestSink } from "../../🧾️document-state/🟦️.ts";
import { IndexedDbDouble } from "../../🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";
import { durableOutbox, OUTBOX_DATABASE_NAME, OUTBOX_STORE } from "../../📮️hub-outbox/🗄️durable/🟦️.ts";
import { bindDurableOutbox } from "../../📮️hub-outbox/🟦️.ts";

test("ordinary ack keeps its batch and dependent custody if release refuses", async () => {
  expect(new Ajv().validate(schema, law)).toBe(true);
  for (const row of law.cases) {
    const local = new IndexedDbDouble();
    const writer = durableOutbox({ factory: local.factory }).writer({ user: "ack", document: row.name });
    const state = newArtifactState({ documentId: row.name, actor: "actor", schema: "fixture", bindings: [] } as never, row.name, { postMessage() {} } as never);
    const sent = { id: "local-a", deps: [] } as never;
    const dependent = { id: "local-b", deps: [law.id] } as never;
    const events: unknown[] = [];
    setWorkerPostTestSink(value => events.push(value));
    bindDurableOutbox(state, writer);
    try {
      writer.append([{ id: law.id, dependencies: [], payload: {} }, { id: law.dependent, dependencies: [law.id], payload: {} }]);
      await writer.settled();
      state.exactLocalEnvelopes.set(sent, { envelope: { mutation_id: law.id, dependencies: [] }, bytes: law.bytes, messages: law.messages } as never);
      state.exactLocalEnvelopes.set(dependent, { envelope: { mutation_id: law.dependent, dependencies: [law.id] }, bytes: 0, messages: 0 } as never);
      state.pendingMutations = [sent, dependent];
      state.pendingBatches.set(law.batchId, [sent]); state.outbox = [dependent];
      state.pendingDocumentBackboneBytes = 0; state.pendingDocumentBackboneMessages = law.messages;
      await expect(handleAck(state, law.batchId, row.stages as never)).rejects.toThrow();
      await writer.settled();
      expect(state.pendingBatches.get(law.batchId)).toEqual([sent]);
      expect(state.outbox).toEqual([dependent]); expect(state.pendingMutations).toEqual([sent, dependent]);
      expect(local.rows(OUTBOX_DATABASE_NAME, OUTBOX_STORE).map(value => value.id)).toEqual([law.id, law.dependent]);
      expect(events).toEqual([]);
      state.pendingDocumentBackboneBytes = law.bytes;
      await handleAck(state, law.batchId, row.stages as never);
      await writer.settled();
      expect(state.pendingBatches.has(law.batchId)).toBe(false);
      expect(local.rows(OUTBOX_DATABASE_NAME, OUTBOX_STORE).map(value => value.id)).toEqual(row.remaining);
      expect(state.pendingMutations).toEqual(row.name === "accepted" ? [dependent] : []);
      expect(state.outbox).toEqual(row.name === "accepted" ? [dependent] : []);
    } finally { setWorkerPostTestSink(null); await writer.close(); }
  }
});
