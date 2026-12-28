/** 🗄️ LAW: on a hub document with a folder, an edit the folder acknowledged while the hub is unreachable stays pending, unsaved and in the durable outbox, so a page killed now resends it; only the hub releases it. */
import { expect, test } from "bun:test";
import type { MutationEnvelope } from "@semio-tech/framework-replication";
import { encodeDocumentArchiveBytes, type PersistenceBinding } from "../../../../../🟦️.ts";
import { saveFailureTextV1 } from "../../../../📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/💾️saved-state/🟦️.ts";
import type { ArtifactState } from "../../🧾️document-state/🟦️.ts";
import { setWorkerPostTestSink } from "../../🧾️document-state/🟦️.ts";
import { captureFolderCoverage, discardUnsavedEdits, folderWorkUnacknowledged, persistFolderArchive, settleFolderArchive, takeFolderCoverage } from "../../📁️folder/✍️write/🟦️.ts";
import { settleCommittedEnvelopes } from "../../🧮️hub-ack/🟦️.ts";
import { bindDurableOutbox, queueOutbox } from "../../📮️hub-outbox/🟦️.ts";
import { createTsCloseEndpointV1 } from "../../🛑️close-preparation/🟦️.ts";

const folder = { kind: "folder", dataClass: "persistedLocalOnly", path: "/tmp/folder-hub-durability" } as const;
const hub = { kind: "hub", dataClass: "persistedShared", baseUrl: "http://127.0.0.1:1", spaceId: "space" } as unknown as PersistenceBinding;

const archive = (name: string) => encodeDocumentArchiveBytes({ parent_pack: new TextEncoder().encode(name), parent_spr: [], members: [] });

function document(bindings: readonly unknown[]) {
  setWorkerPostTestSink(() => {});
  const stored = new Set<string>();
  const state = {
    config: { documentId: "document", bindings }, status: {}, closed: false, docAbort: new AbortController(), socket: null, frontier: null,
    pendingMutations: [] as MutationEnvelope[], outbox: [] as MutationEnvelope[], pendingBatches: new Map(), exactLocalEnvelopes: new Map(), ingestedMutationIds: new Set(), localOnly: new Map(),
    pendingDocumentBackboneBytes: 0, pendingDocumentBackboneMessages: 0, folderArchive: null, folderBootstrapped: false, canonicalFolderMirror: null, follows: () => false, followedPeer: false, peerEdits: [], channel: { postMessage: () => undefined },
  } as unknown as ArtifactState;
  bindDurableOutbox(state, { append: (records: readonly { id: string }[]) => records.forEach((record) => stored.add(record.id)), remove: (ids: readonly string[]) => ids.forEach((id) => stored.delete(id)) } as never);
  const admit = (id: string) => {
    const edit = { id, deps: [] } as unknown as MutationEnvelope;
    state.pendingMutations.push(edit);
    if (bindings.length > 1) queueOutbox(state, [edit]);
    else stored.add(id);
  };
  return { state, stored, admit };
}

async function withFolder(put: () => number, run: () => Promise<void>): Promise<void> {
  const original = globalThis.fetch;
  globalThis.fetch = (async (_url: string, init?: RequestInit) => new Response(null, { status: init?.method === "PUT" ? put() : 204 })) as unknown as typeof fetch;
  try {
    await run();
  } finally {
    globalThis.fetch = original;
  }
}

test("folder settlement waits for the admitted archive write to be acknowledged", async () => {
  const { state, admit } = document([folder]);
  const original = globalThis.fetch, entered = Promise.withResolvers<void>(), release = Promise.withResolvers<void>();
  globalThis.fetch = (async (_url: string, init?: RequestInit) => {
    if (init?.method !== "PUT") return new Response(null, { status: 204 });
    entered.resolve();
    await release.promise;
    return new Response(null, { status: 200 });
  }) as unknown as typeof fetch;
  try {
    admit("edit-1");
    const write = persistFolderArchive(state, folder, archive("one"));
    await entered.promise;
    let result: boolean | undefined;
    const settlement = settleFolderArchive(state, 5_000).then(value => { result = value; });
    await Promise.resolve();
    expect(result).toBeUndefined();
    release.resolve();
    await write;
    await settlement;
    expect(result).toBe(true);
    expect(folderWorkUnacknowledged(state)).toBe(false);
  } finally { release.resolve(); globalThis.fetch = original; }
});

test("folder settlement refuses to claim an admitted edit when no archive is queued", async () => {
  const { state, admit } = document([folder]);
  admit("edit-1");
  expect(await settleFolderArchive(state, 5_000)).toBe(false);
  expect(folderWorkUnacknowledged(state)).toBe(true);
});

test("worker close preparation holds admission until the exact folder write is acknowledged", async () => {
  const { state, admit } = document([folder]);
  const original = globalThis.fetch, entered = Promise.withResolvers<void>(), release = Promise.withResolvers<void>();
  globalThis.fetch = (async (_url: string, init?: RequestInit) => {
    if (init?.method !== "PUT") return new Response(null, { status: 204 });
    entered.resolve(); await release.promise; return new Response(null, { status: 200 });
  }) as unknown as typeof fetch;
  const receipts: { status: string; documentId: string; clientInstanceId: string; requestId: string }[] = [];
  const endpoint = createTsCloseEndpointV1({ lookup: id => id === "document" ? state : undefined, client: () => "client", settle: owner => settleFolderArchive(owner, 5_000), post: receipt => receipts.push(receipt) });
  try {
    admit("edit-1");
    expect(endpoint.admit(state, () => persistFolderArchive(state, folder, archive("one")))).toBe(true);
    await entered.promise;
    endpoint.prepare({ documentId: "document", clientInstanceId: "client", requestId: "r1" });
    expect(endpoint.admit(state, async () => {})).toBe(false);
    expect(receipts).toEqual([]);
    release.resolve();
    for (let i = 0; i < 100 && receipts.length === 0; i++) await new Promise(resolve => setTimeout(resolve, 5));
    expect(receipts).toEqual([{ kind: "closeReceipt", documentId: "document", clientInstanceId: "client", requestId: "r1", status: "ready" }]);
    expect(folderWorkUnacknowledged(state)).toBe(false);
  } finally { release.resolve(); globalThis.fetch = original; }
});

for (const [name, bindings, kept] of [["a hub document keeps the edit until the hub acknowledges it", [folder, hub], 1], ["a folder document releases it once the folder wrote it", [folder], 0]] as const)
  test(name, async () => {
    const { state, stored, admit } = document(bindings);
    admit("edit-1");
    await withFolder(() => 200, () => persistFolderArchive(state, folder, archive("one")));
    expect([state.pendingMutations.length, stored.size, state.status.persisted, folderWorkUnacknowledged(state)]).toEqual([kept, kept, kept === 0, false]);
    if (kept === 0) return;
    settleCommittedEnvelopes(state, ["edit-1"]);
    expect([state.pendingMutations.length, stored.size]).toEqual([0, 0]);
  });

for (const [name, status, failure] of [["a full disk", 507, "quota-exceeded"], ["a lost permission", 403, "folder-write-failed"]] as const)
  test(`${name} keeps the edit, says so and is retried until the folder takes it`, async () => {
    const { state, stored, admit } = document([folder]);
    let answer: number = status;
    let puts = 0;
    admit("edit-1");
    await withFolder(() => ((puts += 1), answer), async () => {
      await persistFolderArchive(state, folder, archive("one"));
      expect([state.pendingMutations.length, stored.size, state.status.persisted, state.status.writeFailure?.code]).toEqual([1, 1, false, failure]);
      for (const locale of ["en", "de"]) expect(saveFailureTextV1(state.status.writeFailure!, locale).length).toBeGreaterThan(0);
      admit("edit-2");
      await persistFolderArchive(state, folder, archive("two"));
      expect([state.pendingMutations.length, puts]).toEqual([2, 2]);
      answer = 200;
      for (let turn = 0; turn < 600 && state.pendingMutations.length > 0; turn += 1) await new Promise((resolve) => setTimeout(resolve, 10));
      expect([state.pendingMutations.length, stored.size, state.status.persisted, state.status.writeFailure]).toEqual([0, 0, true, undefined]);
    });
  });

test("an archive that cannot be decoded is never written, keeps the edit and does not block a later good one", async () => {
  const { state, stored, admit } = document([folder]);
  let puts = 0;
  admit("edit-1");
  await withFolder(() => ((puts += 1), 200), async () => {
    await persistFolderArchive(state, folder, new Uint8Array([1, 2, 3]));
    expect([puts, state.pendingMutations.length, stored.size, state.status.persisted, state.status.writeFailure?.code]).toEqual([0, 1, 1, false, "folder-write-failed"]);
    admit("edit-2");
    await persistFolderArchive(state, folder, archive("two"));
    expect([puts, state.pendingMutations.length, stored.size, state.status.persisted]).toEqual([1, 0, 0, true]);
  });
});

test("an edit admitted after the capture never counts as written by the archive that was being encoded", async () => {
  const { state, stored, admit } = document([folder]);
  admit("edit-1");
  captureFolderCoverage(state);
  admit("edit-2");
  await withFolder(() => 200, () => persistFolderArchive(state, folder, archive("one"), takeFolderCoverage(state)));
  expect([state.pendingMutations.map((edit) => edit.id), [...stored], state.status.persisted]).toEqual([["edit-2"], ["edit-2"], false]);
  await withFolder(() => 200, () => persistFolderArchive(state, folder, archive("two"), takeFolderCoverage(state)));
  expect([state.pendingMutations.length, stored.size, state.status.persisted]).toEqual([0, 0, true]);
});

test("close and discard removes the outbox records and cancels the waiting retry", async () => {
  const { state, stored, admit } = document([folder, hub]);
  let puts = 0;
  admit("edit-1");
  await withFolder(() => ((puts += 1), 507), async () => {
    await persistFolderArchive(state, folder, archive("one"));
    discardUnsavedEdits(state);
    await new Promise((resolve) => setTimeout(resolve, 500));
    expect([puts, state.pendingMutations.length, state.outbox.length, stored.size, folderWorkUnacknowledged(state)]).toEqual([1, 0, 0, 0, false]);
  });
});
