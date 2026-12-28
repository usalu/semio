import { expect, test } from "bun:test";
import type { MutationEnvelope } from "@semio-tech/framework-replication";
import fixture from "./🔣️.json" with { type: "json" };
import { announceStoredPeerEdits, coverPeerEdits, notePeerEdits, releaseStoredPeerEdits } from "../🟦️.ts";

const envelopes = (ids: readonly string[]) => ids.map(id => ({ id }) as MutationEnvelope);

test("announces only peer and local edits captured before a durable archive write", () => {
  const messages: unknown[] = [];
  const state = { peerEdits: [] as string[], channel: { postMessage: (row: unknown) => messages.push(row) } };
  notePeerEdits(state, fixture.before);
  const local = envelopes(fixture.local);
  coverPeerEdits(state, local);
  notePeerEdits(state, fixture.during);
  announceStoredPeerEdits(state, local);
  expect(messages).toEqual([{ kind: "stored", ids: fixture.stored }]);
  expect(state.peerEdits).toEqual(fixture.pending);
});

test("releases local custody once, using only identified stored mutations", () => {
  const state = { peerEdits: [] as string[], pendingMutations: envelopes([...fixture.local, ...fixture.unsaved]), followedPeer: true, follows: () => false };
  const settled: string[] = [];
  for (const ids of fixture.acknowledgements) {
    releaseStoredPeerEdits(state, ids, covered => {
      settled.push(...covered.map(row => row.id));
      state.pendingMutations = state.pendingMutations.filter(row => !covered.includes(row));
    });
    if (ids === null || ids.some(id => typeof id !== "string")) expect(settled).toEqual([]);
  }
  expect(settled).toEqual(fixture.settled);
  expect(state.pendingMutations.map(row => row.id)).toEqual(fixture.unsaved);
});
