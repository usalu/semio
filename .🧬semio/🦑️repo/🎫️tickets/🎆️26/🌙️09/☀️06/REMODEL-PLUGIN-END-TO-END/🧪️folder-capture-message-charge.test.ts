import { encodeDocumentBackboneEnvelopeBatchExact } from "@semio-tech/framework-replication";
import { encodeBackboneMessage } from "../../../../../../../🧰️framework/🔨️modules/🛰️backbone/🔀️message/🟦️.ts";
import { expect, test } from "bun:test";
import { handleLocalMsg, newArtifactState } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/♻️artifact-lifecycle/🟦️.ts";
import { admitAtomicEdit, releaseDocumentBackboneOwnership, withholdUnshareable } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📮️hub-outbox/🟦️.ts";
import { settleCommittedEnvelopes } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧮️hub-ack/🟦️.ts";
import { setWorkerPostTestSink } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧾️document-state/🟦️.ts";

const exact = (id: string, dependencies: string[] = []) => ({ mutation_id: id, document_id: "d", actor: "a", dependencies, observed: null, target: [], diff: { schema: "test.diff", payload: new Uint8Array([1]) }, inverse: { schema: "test.diff", payload: new Uint8Array([0]) }, timestamp: { actor: 1n, physical_ms: 1n, logical: 0n }, transaction: null, verb: null, line: null });
function setup(ids: string[]) {
  const channel = new BroadcastChannel(`charge-${crypto.randomUUID()}`);
  const hub = { kind: "hub", dataClass: "persistedShared", baseUrl: "http://localhost", spaceId: "s" } as const;
  const state = newArtifactState({ documentId: "d", schema: "test.document", actor: "a", bindings: [hub], watchExternal: false } as never, "charge", channel, "client");
  state.pendingDocumentBackboneBytes = 7; state.pendingDocumentBackboneMessages = 1;
  const { rows } = admitAtomicEdit(state, "edit", ids.map((id, i) => exact(id, i === 0 ? ["held"] : []) as never), [], 7, 1);
  state.outbox.push(...rows);
  return { state, rows, close: () => { state.closed = true; channel.close(); } };
}

test("split hub commits preserve the original message charge through the last row", () => {
  setWorkerPostTestSink(() => {});
  const { state, rows, close } = setup(["first", "second"]);
  try {
    settleCommittedEnvelopes(state, ["first"]);
    expect(state.pendingMutations).toEqual([rows[1]!]);
    expect(state.pendingDocumentBackboneBytes).toBe(7);
    expect(state.pendingDocumentBackboneMessages).toBe(1);
    settleCommittedEnvelopes(state, ["first"]);
    expect(state.pendingDocumentBackboneBytes).toBe(7);
    settleCommittedEnvelopes(state, ["second"]);
    expect(state.pendingDocumentBackboneBytes).toBe(0);
    expect(state.pendingDocumentBackboneMessages).toBe(0);
  } finally { close(); setWorkerPostTestSink(null); }
});

test("single row and partial local-only retirement release the message exactly once", () => {
  const single = setup(["one"]), split = setup(["first", "second"]);
  try {
    releaseDocumentBackboneOwnership(single.state, single.rows);
    releaseDocumentBackboneOwnership(single.state, single.rows);
    expect([single.state.pendingDocumentBackboneBytes, single.state.pendingDocumentBackboneMessages]).toEqual([0, 0]);
    split.state.localOnly.set("held", {} as never);
    withholdUnshareable(split.state, [split.rows[0]!]);
    expect([split.state.pendingDocumentBackboneBytes, split.state.pendingDocumentBackboneMessages]).toEqual([7, 1]);
    releaseDocumentBackboneOwnership(split.state, [split.rows[1]!]);
    expect([split.state.pendingDocumentBackboneBytes, split.state.pendingDocumentBackboneMessages]).toEqual([0, 0]);
  } finally { single.close(); split.close(); }
});

test("ordinary backbone admission keeps its exact message charged across split acknowledgments", async () => {
  const channel = new BroadcastChannel(`charge-ordinary-${crypto.randomUUID()}`);
  const state = newArtifactState({ documentId: "d", schema: "test.document", actor: "a", bindings: [], watchExternal: false } as never, "charge-ordinary", channel, "client");
  setWorkerPostTestSink(() => {});
  try {
    const batch = encodeDocumentBackboneEnvelopeBatchExact([exact("first"), exact("second")] as never);
    const message = encodeBackboneMessage({ kind: "mutations", envelopes: batch });
    await handleLocalMsg(state, { kind: "documentBackbone", message });
    const bytes = state.pendingDocumentBackboneBytes;
    expect(bytes).toBeGreaterThan(0);
    expect(state.pendingMutations.length).toBe(2);
    settleCommittedEnvelopes(state, ["first"]);
    expect(state.pendingDocumentBackboneBytes).toBe(bytes);
    expect(state.pendingDocumentBackboneMessages).toBe(1);
    settleCommittedEnvelopes(state, ["second"]);
    expect(state.pendingDocumentBackboneBytes).toBe(0);
    expect(state.pendingDocumentBackboneMessages).toBe(0);
  } finally { state.closed = true; channel.close(); setWorkerPostTestSink(null); }
});
