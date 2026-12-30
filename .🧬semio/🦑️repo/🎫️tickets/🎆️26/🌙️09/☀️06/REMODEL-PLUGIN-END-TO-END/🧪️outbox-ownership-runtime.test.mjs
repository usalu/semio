/** 🧷️ Exercises the real outbox custody transitions with isolated transport ports. */
import { expect, mock, test } from "bun:test";
import { fileURLToPath } from "node:url";

const root = new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📮️hub-outbox/🟦️.ts", import.meta.url);
const stub = (relative, exports) => mock.module(fileURLToPath(new URL(relative, root)), () => exports);
stub("../🧾️document-state/🟦️.ts", { emitEvent() {} });
stub("../../../../🟦️.ts", { localCommandRejectionV1() {}, noteAuthoredEnvelopeIds(set, ids) { ids.forEach(id => set.add(id)); } });
stub("../🌉️wire-bridge/🟦️.ts", { opaqueEnvelopeFromWire: value => ({ id: value.mutation_id }), exactWireEnvelope() {}, nextWireTimestamp() {}, toWireEnvelope() {} });
stub("../⚙️constants/🟦️.ts", { PENDING_MUTATIONS_QUEUE_LIMIT: 100 });
stub("./✂️batch-cut/🟦️.ts", { nextHubBatch() {} });
stub("../📦️atomic-hub-group/🚿️queue/🟦️.ts", { atomicHubBarrier() {}, atomicHubRows() {}, flushPendingAtomicHubGroup() {}, madeOrder() {} });
stub("../🫧️blob-transfer/🚚️document/🟦️.ts", { hubImagesHeld() {} });
stub("../🫥️payload-transfer/🚚️document/🟦️.ts", { submitHubBatch() {} });
stub("../🚦️document-status/🟦️.ts", { archiveBinding() {}, setStatus() {} });
stub("../🧩️actor-wire-helpers/🟦️.ts", { hubBinding() {} });
const outbox = await import(root.href);

test("captured atomic rows retain their one shared charge until their exact owner releases", () => {
  const state = { exactLocalEnvelopes: new WeakMap(), pendingMutations: [], ingestedMutationIds: new Set(), pendingDocumentBackboneBytes: 42, pendingDocumentBackboneMessages: 1, localOnly: new Map() };
  const persisted = [], removed = [];
  outbox.bindDurableOutbox(state, { append: rows => persisted.push(...rows), remove: ids => removed.push(ids) });
  const exact = ["first", "second"].map(mutation_id => ({ mutation_id, dependencies: [] }));
  const edit = outbox.admitAtomicEdit(state, "edit", exact, [], 42, 1);
  const permit = Symbol("capture");
  outbox.markCapturedEnvelopeV1(state, edit.rows[0], permit);
  outbox.releaseDocumentBackboneOwnership(state, edit.rows);
  expect(state.pendingDocumentBackboneBytes).toBe(42); expect(state.pendingDocumentBackboneMessages).toBe(1);
  expect(removed).toEqual([["second"]]);
  outbox.finishCapturedEnvelopeV1(state, edit.rows[0], Symbol("foreign"));
  expect(state.pendingDocumentBackboneBytes).toBe(42);
  outbox.finishCapturedEnvelopeV1(state, edit.rows[0], permit);
  expect(state.pendingDocumentBackboneBytes).toBe(0); expect(state.pendingDocumentBackboneMessages).toBe(0);
  expect(removed).toEqual([["second"], ["first"]]);
  expect(JSON.stringify(persisted)).not.toContain("capturePermit");
  expect(JSON.stringify(persisted)).not.toContain("captureRetirement");
});

test("withholding a captured row defers the charge until capture retirement", () => {
  const state = { config: {}, exactLocalEnvelopes: new WeakMap(), pendingMutations: [], ingestedMutationIds: new Set(), pendingDocumentBackboneBytes: 42, pendingDocumentBackboneMessages: 1, localOnly: new Map([["private", {}]]) };
  const persisted = [];
  outbox.bindDurableOutbox(state, { append: rows => persisted.push(...rows), remove() {} });
  const exact = [{ mutation_id: "held", dependencies: ["private"], diff: { payload: new Uint8Array() }, inverse: { payload: new Uint8Array() } }];
  const edit = outbox.admitAtomicEdit(state, "edit", exact, [], 42, 1);
  const permit = Symbol("capture");
  outbox.markCapturedEnvelopeV1(state, edit.rows[0], permit);
  expect(outbox.withholdUnshareable(state, edit.rows)).toEqual([]);
  expect(state.pendingDocumentBackboneBytes).toBe(42);
  expect(state.exactLocalEnvelopes.get(edit.rows[0]).captureRetirement).toBe("withhold");
  outbox.finishCapturedEnvelopeV1(state, edit.rows[0], permit);
  expect(state.pendingDocumentBackboneBytes).toBe(0); expect(state.pendingDocumentBackboneMessages).toBe(0);
  expect(state.exactLocalEnvelopes.get(edit.rows[0])).toEqual({ envelope: exact[0], bytes: 0, messages: 0 });
  expect(persisted.at(-1).payload).toEqual({ exact: exact[0], localOnly: true });
});
