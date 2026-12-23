/** 🔒️ LAW: an atomic edit group is stored in one append or not at all, counts as unsaved until the hub or folder holds it, is
 * covered by an archive captured while it was still being sealed, and a group the hub cannot take as stored is kept, shown as
 * unsaved and never split, without holding back edits that do not depend on it. */
import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { encodeDocumentBackboneEnvelopeBatchExact, type ExactWireMutationEnvelope } from "@semio-tech/framework-replication";
import { encodeDocumentArchiveBytes, type ArtifactActorConfig } from "../../../../../🟦️.ts";
import { encodeBackboneMessage } from "../../../../../../../🔨️modules/🛰️backbone/🔀️message/🟦️.ts";
import { handleLocalMsg, newArtifactState } from "../../♻️artifact-lifecycle/🟦️.ts";
import { artifacts, setWorkerPostTestSink } from "../../🧾️document-state/🟦️.ts";
import { retireAtomicHubSocket } from "../../📦️atomic-hub-group/🟦️.ts";
import { bindDurableOutbox, flushMutationsToHubIfReady } from "../../📮️hub-outbox/🟦️.ts";
import fixtures from "./🧫️fixtures/🔣️.json";

const actor = `hub.v1.${"a".repeat(64)}`;
const documentId = "document";
const folder = { kind: "folder", dataClass: "persistedLocalOnly", path: "/tmp/atomic-edit-durability" } as const;
const hub = { kind: "hub", dataClass: "persistedShared", baseUrl: "http://127.0.0.1:1", spaceId: "space" } as const;
let serial = 0;

const row = (id: string, dependencies: string[] = [], grouped = true, bytes = fixtures.payloadBytes): ExactWireMutationEnvelope => ({
  mutation_id: id, document_id: documentId, actor, dependencies, observed: null, target: [], diff: { schema: "test.diff", payload: new Uint8Array(bytes).fill(1) }, inverse: { schema: "test.diff", payload: new Uint8Array([0]) },
  timestamp: { actor: 1n, physical_ms: 1n, logical: 0n }, transaction: grouped ? { id: "transaction-1", tool: "draw#original-media" } : null, verb: null, line: null,
});

function parts(): Uint8Array[] {
  const editId = Buffer.from("atomic-edit-1");
  const full = Buffer.concat([Buffer.from([0x80, 0, 0x47, 0, editId.length]), editId, encodeDocumentBackboneEnvelopeBatchExact(fixtures.rows.map((id) => row(id)))]);
  const digest = createHash("sha256").update(full).digest();
  return Array.from({ length: Math.ceil(full.length / 65_536) }, (_, ordinal) => {
    const header = Buffer.alloc(42);
    header.set([0x80, 0, 0x47, 1]);
    header.set(digest, 4);
    header.writeUInt32LE(full.length, 36);
    header.writeUInt16LE(ordinal, 40);
    return new Uint8Array(Buffer.concat([header, full.subarray(ordinal * 65_536, (ordinal + 1) * 65_536)]));
  });
}

const message = (envelopes: Uint8Array) => ({ kind: "documentBackbone", message: encodeBackboneMessage({ kind: "mutations", envelopes }) }) as const;

function document(bindings: readonly unknown[]) {
  setWorkerPostTestSink(() => {});
  serial += 1;
  const state = newArtifactState({ documentId, schema: "test.document", actor, bindings, watchExternal: false } as unknown as ArtifactActorConfig, `space/atomic-${serial}`, new BroadcastChannel(`atomic-${serial}`), "client");
  artifacts.set(state.runtimeKey, state);
  Object.assign(state, {
    actor, hubActorReady: true, currentPack: new Uint8Array(1), currentSpr: new Uint8Array(1), verifiedColdPair: { assertCurrent() {} },
    frontier: { document_id: documentId, head_edit_ordinal: 0, head_edit_id: "", last_commit_seq: 0, chain_hash: Array(32).fill(0) },
    executionTargetLease: bindings.includes(hub) ? { live: true, fields: () => ({ grant: { write: true } }) } : null,
  });
  const appends: string[][] = [];
  const stored = new Set<string>();
  bindDurableOutbox(state, {
    append: (records: readonly { id: string }[]) => (appends.push(records.map((record) => record.id)), records.forEach((record) => stored.add(record.id))),
    remove: (ids: readonly string[]) => ids.forEach((id) => stored.delete(id)),
  } as never);
  const sent: Uint8Array[] = [];
  const socket = { readyState: WebSocket.OPEN, send: (bytes: Uint8Array) => void sent.push(bytes), close() {} } as unknown as WebSocket;
  const close = () => (artifacts.delete(state.runtimeKey), state.channel.close());
  return { state, appends, stored, sent, socket, close };
}

async function withFolder(run: () => Promise<void>): Promise<void> {
  const original = globalThis.fetch;
  globalThis.fetch = (async (_url: string, init?: RequestInit) => new Response(null, { status: init?.method === "PUT" ? 200 : 204 })) as unknown as typeof fetch;
  try {
    await run();
  } finally {
    globalThis.fetch = original;
  }
}

for (const [name, bindings] of [["folder", [folder]], ["hub", [hub]]] as const)
  test(`${name}: nothing is stored before the last part, then every row in one append`, async () => {
    const { state, appends, close } = document(bindings);
    const [first, ...rest] = parts();
    expect(rest.length).toBeGreaterThan(0);
    await handleLocalMsg(state, message(first!));
    expect([appends.length, state.pendingMutations.length]).toEqual([0, 0]);
    for (const part of rest) await handleLocalMsg(state, message(part));
    expect([appends, state.pendingMutations.length, state.status.persisted]).toEqual([[fixtures.rows], fixtures.rows.length, false]);
    close();
  });

test("an archive captured while the group is still being sealed covers it", async () => {
  const { state, stored, close } = document([folder]);
  const all = parts();
  for (const part of all.slice(0, -1)) await handleLocalMsg(state, message(part));
  await withFolder(async () => {
    const sealing = handleLocalMsg(state, message(all.at(-1)!));
    void handleLocalMsg(state, { kind: "localDocumentArchiveCapture" });
    expect(state.pendingMutations.length).toBe(0);
    await handleLocalMsg(state, { kind: "localDocumentArchive", archive: encodeDocumentArchiveBytes({ parent_pack: new TextEncoder().encode("one"), parent_spr: [], members: [] }) });
    await sealing;
  });
  expect([state.pendingMutations.length, stored.size, state.status.persisted]).toEqual([0, 0, true]);
  close();
});

test("a group authored by another hub actor is kept, shown unsaved and not sent", async () => {
  const { state, stored, sent, socket, close } = document([hub]);
  for (const part of parts()) await handleLocalMsg(state, message(part));
  Object.assign(state, { actor: `hub.v1.${"b".repeat(64)}`, socket });
  flushMutationsToHubIfReady(state);
  expect([sent.length, state.pendingMutations.length, stored.size, state.status.persisted, state.status.writeFailure?.code]).toEqual([0, 3, 3, false, "hub-rejected"]);
  close();
});

for (const reason of fixtures.closeReasons)
  test(`a hub closing with ${reason} is not sent the group again; only dependent edits wait behind it`, async () => {
    const { state, sent, socket, close } = document([hub]);
    const all = parts();
    for (const part of all) await handleLocalMsg(state, message(part));
    state.socket = socket;
    flushMutationsToHubIfReady(state);
    expect(sent.length).toBe(all.length);
    retireAtomicHubSocket(state, socket, reason);
    sent.length = 0;
    flushMutationsToHubIfReady(state);
    expect([sent.length, state.status.writeFailure?.code]).toEqual([0, "hub-rejected"]);
    await handleLocalMsg(state, message(encodeDocumentBackboneEnvelopeBatchExact([row("independent", [], false, 1)])));
    await handleLocalMsg(state, message(encodeDocumentBackboneEnvelopeBatchExact([row("dependent", [fixtures.rows[0]!], false, 1)])));
    expect([[...state.pendingBatches.values()].flat().map((edit) => edit.id), state.outbox.map((edit) => edit.id), state.pendingMutations.length]).toEqual([["independent"], ["dependent"], 5]);
    close();
  });

test("close and discard removes a held group and its records", async () => {
  const { state, stored, close } = document([hub]);
  for (const part of parts()) await handleLocalMsg(state, message(part));
  await handleLocalMsg(state, { kind: "discardUnsaved" });
  expect([state.pendingMutations.length, stored.size, state.pendingDocumentBackboneBytes, state.pendingDocumentBackboneMessages]).toEqual([0, 0, 0, 0]);
  close();
});
