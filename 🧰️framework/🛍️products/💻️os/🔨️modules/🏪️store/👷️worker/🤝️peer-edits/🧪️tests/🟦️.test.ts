import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import type { MutationEnvelope } from "@semio-tech/framework-replication";
import fixture from "./🔣️.json" with { type: "json" };
import { announceStoredPeerEdits, coverPeerEdits, notePeerEdits, releaseStoredPeerEdits } from "../🟦️.ts";

const envelopes = (ids: readonly string[]) => ids.map(id => ({ id }) as MutationEnvelope);

test("new peer edits do not revisit the pending ledger", () => {
  let visits = 0;
  const peerEdits = new Set(fixture.before);
  const iterate = peerEdits[Symbol.iterator].bind(peerEdits);
  peerEdits[Symbol.iterator] = () => { visits++; return iterate(); };
  const state = {peerEdits};
  notePeerEdits(state, fixture.during);
  expect(visits).toBe(0);
  expect(state.peerEdits).toBe(peerEdits);

  const database = new Database(":memory:");
  try {
    database.run("CREATE TABLE peer_ids (seq INTEGER PRIMARY KEY, id TEXT UNIQUE)");
    const add = database.query("INSERT OR IGNORE INTO peer_ids (id) VALUES (?)");
    for (const id of [...fixture.before, ...fixture.during]) add.run(id);
    const rows = database.query("SELECT id FROM peer_ids ORDER BY seq").all() as {id: string}[];
    expect([...peerEdits]).toEqual(rows.map(row => row.id));
  } finally { database.close(); }
});

test("announces only peer and local edits captured before a durable archive write", () => {
  const messages: unknown[] = [];
  const state = { peerEdits: new Set<string>(), channel: { postMessage: (row: unknown) => messages.push(row) } };
  notePeerEdits(state, fixture.before);
  const local = envelopes(fixture.local);
  coverPeerEdits(state, local);
  notePeerEdits(state, fixture.during);
  announceStoredPeerEdits(state, local);
  expect(messages).toEqual([{ kind: "stored", ids: fixture.stored }]);
  expect([...state.peerEdits]).toEqual(fixture.pending);
});

test("releases local custody once, using only identified stored mutations", () => {
  const state = { peerEdits: new Set<string>(), pendingMutations: envelopes([...fixture.local, ...fixture.unsaved]), followedPeer: true, follows: () => false };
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
