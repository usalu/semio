/** 🔒️ LAW: an atomic edit group is stored in one append or not at all, counts as unsaved until the hub or folder holds it, is
 * covered by an archive captured while it was still being sealed, and a group the hub cannot take as stored is kept, shown as
 * unsaved and never split, without holding back edits that do not depend on it. */
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { createHash } from "node:crypto";
import { DOCUMENT_BACKBONE_RETENTION_LIMITS, encodeDocumentBackboneEnvelopeBatchExact, type ExactWireMutationEnvelope } from "@semio-tech/framework-replication";
import { encodeDocumentArchiveBytes, type ArtifactActorConfig } from "../../../../../🟦️.ts";
import { encodeBackboneMessage } from "../../../../../../../🔨️modules/🛰️backbone/🔀️message/🟦️.ts";
import { handleLocalMsg, newArtifactState } from "../../♻️artifact-lifecycle/🟦️.ts";
import { enqueueLocalMutation } from "../../♻️artifact-lifecycle/📨️mutation-ingress.ts";
import { artifacts, setWorkerPostTestSink } from "../../🧾️document-state/🟦️.ts";
import { acknowledgeAtomicHubGroup, relayAtomicHubPart, retireAtomicHubDocument, retireAtomicHubSocket } from "../../📦️atomic-hub-group/🟦️.ts";
import { bindDurableOutbox, durableOutboxBound, flushMutationsToHubIfReady } from "../../📮️hub-outbox/🟦️.ts";
import fixtures from "./🧫️fixtures/🔣️.json";
import retention from "./🧫️fixtures/retention.json";
import { PENDING_MUTATIONS_QUEUE_LIMIT } from "../../⚙️constants/🟦️.ts";

const actor = `hub.v1.${"a".repeat(64)}`;
const documentId = "document";
const folder = { kind: "folder", dataClass: "persistedLocalOnly", path: "/tmp/atomic-edit-durability" } as const;
const hub = { kind: "hub", dataClass: "persistedShared", baseUrl: "http://127.0.0.1:1", spaceId: "space" } as const;
let serial = 0;

const row = (id: string, dependencies: string[] = [], grouped = true, bytes = fixtures.payloadBytes): ExactWireMutationEnvelope => ({
  mutation_id: id, document_id: documentId, actor, dependencies, observed: null, target: [], diff: { schema: "test.diff", payload: new Uint8Array(bytes).fill(1) }, inverse: { schema: "test.diff", payload: new Uint8Array([0]) },
  timestamp: { actor: 1n, physical_ms: 1n, logical: 0n }, transaction: grouped ? { id: "transaction-1", tool: "draw#original-media" } : null, verb: null, line: null,
});

function parts(edit = "atomic-edit-1", ids: readonly string[] = fixtures.rows): Uint8Array[] {
  const editId = Buffer.from(edit);
  const full = Buffer.concat([Buffer.from([0x80, 0, 0x47, 0, editId.length]), editId, encodeDocumentBackboneEnvelopeBatchExact(ids.map((id) => row(id)))]);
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

function retentionOracle(state: ReturnType<typeof document>["state"], wire: readonly Uint8Array[]) {
  const database = new Database(":memory:");
  const measure = database.query("SELECT coalesce(sum(frames.value), 0) AS bytes, count(*) AS messages FROM json_each(?1) AS retained JOIN json_each(?2) AS frames ON retained.value = frames.key");
  const sizes = JSON.stringify(wire.map(part => message(part).message.length));
  return {
    expectParts(ordinals: readonly number[]) {
      const expected = measure.get(JSON.stringify(ordinals), sizes);
      expect({ bytes: state.pendingDocumentBackboneBytes, messages: state.pendingDocumentBackboneMessages }).toEqual(expected);
    },
    close: () => database.close(),
  };
}

test("hub charges only accepted parts and acknowledges the sealed charge once", async () => {
  const { state, appends, stored, close, socket } = document([hub]);
  const wire = parts(), oracle = retentionOracle(state, wire);
  const admit = (part: Uint8Array) => handleLocalMsg(state, message(part));
  const other = wire[0]!.slice();
  other[4] = other[4]! ^ 1;
  try {
    await admit(wire[0]!);
    oracle.expectParts(retention.retained.partial);
    await expect(admit(wire[0]!)).rejects.toThrow(retention.errors.duplicate);
    oracle.expectParts(retention.retained.partial);
    await expect(admit(other)).rejects.toThrow(retention.errors.foreign);
    oracle.expectParts(retention.retained.partial);
    await admit(wire[1]!);
    oracle.expectParts(retention.retained.whole);
    expect(appends).toEqual([fixtures.rows]);

    const id = state.nextBatchId;
    state.socket = socket;
    flushMutationsToHubIfReady(state);
    const accepted = { Applied: { outcome: "Accepted" } } as const;
    expect(acknowledgeAtomicHubGroup(state, id, [accepted])).toBe(true);
    oracle.expectParts(retention.retained.whole);
    expect(stored.size).toBe(fixtures.rows.length);
    expect(acknowledgeAtomicHubGroup(state, id, [accepted, "Persisted"])).toBe(true);
    oracle.expectParts(retention.retained.empty);
    expect(stored.size).toBe(0);
    expect(acknowledgeAtomicHubGroup(state, id, [accepted, "Persisted"])).toBe(false);
    oracle.expectParts(retention.retained.empty);
  } finally { oracle.close(); close(); }
});

for (const failure of ["digest", "capacity", "writer"] as const) {
  test(`hub returns the whole reservation after a final ${failure} failure and admits a retry`, async () => {
    const { state, appends, close } = document([hub]);
    const wire = parts(), oracle = retentionOracle(state, wire);
    const admit = (part: Uint8Array) => handleLocalMsg(state, message(part));
    const final = wire[1]!.slice();
    const writer = durableOutboxBound(state)!;
    if (failure === "digest") final[final.length - 1] = final[final.length - 1]! ^ 1;
    if (failure === "capacity") state.pendingMutations = new Array(PENDING_MUTATIONS_QUEUE_LIMIT).fill({ id: "ordinary" }) as never;
    if (failure === "writer") bindDurableOutbox(state, { ...writer, append: () => { throw new Error(retention.errors.writer); } });
    try {
      await admit(wire[0]!);
      await expect(admit(final)).rejects.toThrow(retention.errors[failure]);
      oracle.expectParts(retention.retained.empty);
      expect(appends).toEqual([]);
      expect(state.pendingMutations.length).toBe(failure === "capacity" ? PENDING_MUTATIONS_QUEUE_LIMIT : 0);
      state.pendingMutations = [];
      bindDurableOutbox(state, writer);
      for (const part of wire) await admit(part);
      oracle.expectParts(retention.retained.whole);
      expect(appends).toEqual([fixtures.rows]);
    } finally { oracle.close(); close(); }
  });
}

for (const retired of [false, true]) {
  test(`hub keeps the sealing reservation exact when ${retired ? "the owner retires" : "another part overlaps"}`, async () => {
    const { state, appends, close } = document([hub]);
    const wire = parts(), oracle = retentionOracle(state, wire);
    const admit = (part: Uint8Array) => relayAtomicHubPart(state, { kind: "atomic-part", part, message: message(part).message });
    const entered = Promise.withResolvers<void>(), finish = Promise.withResolvers<void>();
    const subtle = crypto.subtle, original = subtle.digest.bind(subtle), saved = Object.getOwnPropertyDescriptor(subtle, "digest");
    Object.defineProperty(subtle, "digest", { configurable: true, value: async (...args: Parameters<SubtleCrypto["digest"]>) => {
      entered.resolve();
      await finish.promise;
      return original(...args);
    } });
    let cleanup: Promise<unknown> | undefined;
    try {
      await admit(wire[0]!);
      const sealed = admit(wire[1]!);
      cleanup = sealed.catch(() => undefined);
      await entered.promise;
      if (retired) {
        retireAtomicHubDocument(state);
        oracle.expectParts(retention.retained.empty);
        finish.resolve();
        await expect(sealed).rejects.toThrow(retention.errors.retired);
        oracle.expectParts(retention.retained.empty);
        expect(appends).toEqual([]);
      } else {
        await expect(admit(wire[0]!)).rejects.toThrow(retention.errors.overlap);
        oracle.expectParts(retention.retained.whole);
        finish.resolve();
        await sealed;
        oracle.expectParts(retention.retained.whole);
        expect(appends).toEqual([fixtures.rows]);
      }
    } finally {
      finish.resolve();
      await cleanup;
      if (saved) Object.defineProperty(subtle, "digest", saved);
      else Reflect.deleteProperty(subtle, "digest");
      oracle.close();
      close();
    }
  });
}

test("actor receives the exact part outcome while a prior group's acknowledgement changes the ledger", async () => {
  const { admitLocalDocumentBackboneV1: admit } = await import("../../♻️artifact-lifecycle/🟦️.ts");
  expect(typeof admit).toBe("function");
  const { state, appends, close, socket } = document([hub]);
  const earlier = parts("older-edit", retention.admission.olderRows), current = parts();
  const oracle = retentionOracle(state, current);
  const accepted = { Applied: { outcome: "Accepted" } } as const;
  const gate = Promise.withResolvers<void>(), finish = Promise.withResolvers<void>();
  const subtle = crypto.subtle, original = subtle.digest.bind(subtle), saved = Object.getOwnPropertyDescriptor(subtle, "digest");
  let cleanup: Promise<unknown> | undefined;
  try {
    expect(await admit(state, new Uint8Array([0xff]))).toBe(retention.admission.refused);
    const foreign = { ...row("foreign", [], false, 1), document_id: "another-document" };
    expect(await admit(state, message(encodeDocumentBackboneEnvelopeBatchExact([foreign])).message)).toBe(retention.admission.refused);
    for (const part of earlier) expect(await admit(state, message(part).message)).toBe(retention.admission.accepted);
    const pendingBatch = state.nextBatchId;
    state.socket = socket;
    flushMutationsToHubIfReady(state);
    expect(await admit(state, message(current[0]!).message)).toBe(retention.admission.accepted);

    Object.defineProperty(subtle, "digest", { configurable: true, value: async (...args: Parameters<SubtleCrypto["digest"]>) => {
      gate.resolve();
      await finish.promise;
      return original(...args);
    } });
    const before = state.pendingDocumentBackboneMessages;
    const final = admit(state, message(current[1]!).message);
    cleanup = final.catch(() => undefined);
    await gate.promise;
    expect(acknowledgeAtomicHubGroup(state, pendingBatch, [accepted, "Persisted"])).toBe(true);
    finish.resolve();
    expect(await final).toBe(retention.admission.accepted);
    oracle.expectParts(retention.retained.whole);
    expect(state.pendingDocumentBackboneMessages - before).toBe(retention.admission.delta);
    expect(appends).toEqual([retention.admission.olderRows, fixtures.rows]);
  } finally {
    finish.resolve();
    await cleanup;
    if (saved) Object.defineProperty(subtle, "digest", saved);
    else Reflect.deleteProperty(subtle, "digest");
    oracle.close();
    close();
  }
});

test("folder capture includes queued edits admitted before it and excludes the later ordinary edit", async () => {
  const { state, appends, stored, close } = document([folder]);
  const first = parts(), second = parts("older-edit", retention.admission.olderRows);
  const gate = Promise.withResolvers<void>(), finish = Promise.withResolvers<void>();
  const subtle = crypto.subtle, original = subtle.digest.bind(subtle), saved = Object.getOwnPropertyDescriptor(subtle, "digest");
  let cleanup: Promise<unknown> | undefined;
  try {
    await handleLocalMsg(state, message(first[0]!));
    Object.defineProperty(subtle, "digest", { configurable: true, value: async (...args: Parameters<SubtleCrypto["digest"]>) => {
      gate.resolve();
      await finish.promise;
      return original(...args);
    } });
    const firstFinal = handleLocalMsg(state, message(first[1]!));
    await gate.promise;
    const queued = second.map(part => handleLocalMsg(state, message(part)));
    await handleLocalMsg(state, { kind: "localDocumentArchiveCapture" });
    const later = row(retention.ingress.later, [retention.admission.olderRows[0]!], false, 1);
    const ordinary = handleLocalMsg(state, message(encodeDocumentBackboneEnvelopeBatchExact([later])));
    cleanup = Promise.allSettled([firstFinal, ...queued, ordinary]);
    expect(state.pendingMutations).toEqual([]);
    finish.resolve();
    expect((await cleanup as PromiseSettledResult<unknown>[]).map(result => result.status)).toEqual(["fulfilled", "fulfilled", "fulfilled", "fulfilled"]);
    expect(state.pendingMutations.map(item => item.id)).toEqual([...fixtures.rows, ...retention.admission.olderRows, retention.ingress.later]);
    expect(appends.slice(0, 2)).toEqual([fixtures.rows, retention.admission.olderRows]);

    await withFolder(async () => {
      await handleLocalMsg(state, { kind: "localDocumentArchive", archive: encodeDocumentArchiveBytes({ parent_pack: new TextEncoder().encode("captured"), parent_spr: [], members: [] }) });
    });
    expect(state.pendingMutations.map(item => item.id)).toEqual([retention.ingress.later]);
    for (const id of [...fixtures.rows, ...retention.admission.olderRows]) expect(stored.has(id)).toBe(false);
  } finally {
    finish.resolve();
    await cleanup;
    if (saved) Object.defineProperty(subtle, "digest", saved);
    else Reflect.deleteProperty(subtle, "digest");
    close();
  }
});

for (const scenario of ["failed-head", "discard"] as const) {
  test(`hub local intake handles ${scenario} without publishing cancelled rows or poisoning a later edit`, async () => {
    const { state, appends, close } = document([hub]);
    const first = parts(), second = parts("older-edit", retention.admission.olderRows);
    const final = first[1]!.slice();
    if (scenario === "failed-head") final[final.length - 1] = final[final.length - 1]! ^ 1;
    const gate = Promise.withResolvers<void>(), finish = Promise.withResolvers<void>();
    const subtle = crypto.subtle, original = subtle.digest.bind(subtle), saved = Object.getOwnPropertyDescriptor(subtle, "digest");
    let cleanup: Promise<PromiseSettledResult<void>[]> | undefined;
    try {
      await handleLocalMsg(state, message(first[0]!));
      Object.defineProperty(subtle, "digest", { configurable: true, value: async (...args: Parameters<SubtleCrypto["digest"]>) => {
        gate.resolve();
        await finish.promise;
        return original(...args);
      } });
      const head = handleLocalMsg(state, message(final));
      await gate.promise;
      cleanup = Promise.allSettled([head, ...second.map(part => handleLocalMsg(state, message(part)))]);
      if (scenario === "discard") await handleLocalMsg(state, { kind: "discardUnsaved" });
      finish.resolve();
      expect((await cleanup).map(result => result.status)).toEqual(retention.ingress[scenario]);
      if (scenario === "discard") {
        expect(appends).toEqual([]);
        expect([state.pendingDocumentBackboneMessages, state.pendingDocumentBackboneBytes]).toEqual([0, 0]);
        for (const part of second) await handleLocalMsg(state, message(part));
      }
      expect(appends).toEqual([retention.admission.olderRows]);
      expect(state.pendingMutations.map(item => item.id)).toEqual(retention.admission.olderRows);
    } finally {
      finish.resolve();
      await cleanup;
      if (saved) Object.defineProperty(subtle, "digest", saved);
      else Reflect.deleteProperty(subtle, "digest");
      close();
    }
  });
}

test("ingress bounds waiting backbone bytes and rechecks the owner before running each received message", async () => {
  const { state, close } = document([hub]);
  const finish = Promise.withResolvers<void>();
  const current = enqueueLocalMutation(state, 0, 0, async () => {
    await finish.promise;
    return [];
  });
  const called: string[] = [];
  const rejected: unknown[] = [];
  let settlers: Promise<PromiseSettledResult<unknown>[]> | undefined;
  try {
    const waiting = enqueueLocalMutation(state, DOCUMENT_BACKBONE_RETENTION_LIMITS.maximumBytes, 0, () => {
      called.push("old-owner");
      return [];
    }, error => rejected.push(error));
    settlers = Promise.allSettled([waiting]);
    const overflow = enqueueLocalMutation(state, 1, 0, () => {
      called.push("overflow");
      return [];
    }, error => rejected.push(error));
    await expect(overflow).rejects.toThrow("document mutation ingress: outbox capacity");
    state.openClientInstanceId = "new-client";
    const next = enqueueLocalMutation(state, 0, 1, () => {
      called.push("new-owner");
      return [];
    });
    finish.resolve();
    await current;
    expect((await settlers).map(result => result.status)).toEqual(["rejected"]);
    expect(await next).toEqual([]);
    expect(rejected.map(String)).toEqual(["Error: document mutation ingress: outbox capacity", "Error: document mutation ingress: retired owner"]);
    expect(called).toEqual(["new-owner"]);
  } finally {
    finish.resolve();
    await settlers;
    await current;
    close();
  }
});
