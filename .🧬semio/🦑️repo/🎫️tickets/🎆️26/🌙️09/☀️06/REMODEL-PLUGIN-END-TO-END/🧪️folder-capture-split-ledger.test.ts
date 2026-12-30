import { expect, test } from "bun:test";
import { newArtifactState } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/♻️artifact-lifecycle/🟦️.ts";
import { settleCommittedEnvelopes } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧮️hub-ack/🟦️.ts";
import { setWorkerPostTestSink } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧾️document-state/🟦️.ts";

test("an independent committed id can retire a message charge while its sibling stays", () => {
  const channel = new BroadcastChannel(`split-ledger-${crypto.randomUUID()}`);
  const state = newArtifactState({ documentId: "d", schema: "test.document", actor: "a", bindings: [], watchExternal: false } as never, "split-ledger", channel, "client");
  const first = { id: "first" } as never, second = { id: "second" } as never;
  state.pendingMutations.push(first, second); state.outbox.push(first, second);
  state.exactLocalEnvelopes.set(first, { envelope: { mutation_id: "first" }, bytes: 7, messages: 1 } as never);
  state.exactLocalEnvelopes.set(second, { envelope: { mutation_id: "second" }, bytes: 0, messages: 0 } as never);
  state.pendingDocumentBackboneBytes = 7; state.pendingDocumentBackboneMessages = 1;
  setWorkerPostTestSink(() => {});
  try {
    settleCommittedEnvelopes(state, ["first"]);
    expect(state.pendingMutations).toEqual([second]);
    expect(state.exactLocalEnvelopes.get(second)).toBeDefined();
    expect(state.pendingDocumentBackboneBytes).toBe(0);
    expect(state.pendingDocumentBackboneMessages).toBe(0);
  } finally { state.closed = true; channel.close(); setWorkerPostTestSink(null); }
});
