import { bindDurableOutbox, withholdUnshareable } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📮️hub-outbox/🟦️.ts";
import { artifacts } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧾️document-state/🟦️.ts";
import { closeArtifactRuntime } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🛑️session-teardown/🟦️.ts";
import { settleCommittedEnvelopes } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧮️hub-ack/🟦️.ts";
import { expect, test } from "bun:test";
import { encodeDocumentArchiveBytes } from "../../../../../../../🧰️framework/🔨️modules/🪢️wire-contracts/📦️archive/🟦️.ts";
import { newArtifactState } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/♻️artifact-lifecycle/🟦️.ts";
import { createFolderArchiveCustodyV1, discardUnsavedEdits, persistFolderArchive, trackSealingEdit } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📁️folder/✍️write/🟦️.ts";
import { setStatus } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🚦️document-status/🟦️.ts";
import { setWorkerPostTestSink } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧾️document-state/🟦️.ts";

test("exclusive custody yields a failed retry only after late coverage and retains unsaved status", async () => {
  const binding = { kind: "folder", dataClass: "persistedLocalOnly", path: "/tmp/exclusive-custody" } as const;
  const channel = new BroadcastChannel(`custody-${crypto.randomUUID()}`);
  const state = newArtifactState({ documentId: "d", schema: "test.document", actor: "a", bindings: [binding], watchExternal: false } as never, "custody", channel, "client");
  const previous = globalThis.fetch;
  const archive = encodeDocumentArchiveBytes({ parent_pack: new Uint8Array([1]), parent_spr: new Uint8Array([2]), members: [] });
  let puts = 0, release!: (rows: never[]) => void, failed!: () => void;
  const sealing = new Promise<never[]>(resolve => { release = resolve; });
  const failedPut = new Promise<void>(resolve => { failed = resolve; });
  setWorkerPostTestSink(() => {});
  globalThis.fetch = (async (_url: string, init?: RequestInit) => {
    if (init?.method !== "PUT") return new Response(null, { status: 204 });
    if (++puts === 1) { failed(); return new Response(null, { status: 507 }); }
    return new Response(null, { status: 200 });
  }) as typeof fetch;
  try {
    state.folderArchive = archive;
    setStatus(state, {});
    expect(state.status.persisted).toBe(true);
    const custody = createFolderArchiveCustodyV1(state);
    const a = await custody.prepare("auto");
    let bReady = false;
    const bPromise = custody.prepare("manual").then(value => { bReady = true; return value; });
    const result = custody.submit(a, binding, archive);
    await failedPut;
    expect(bReady).toBe(false);
    expect(state.status.persisted).toBe(false);
    release([]);
    expect(await result).toEqual({ kind: "reschedule", retryAfterMs: 200 });
    const b = await bPromise;
    expect(state.status.persisted).toBe(false);
    expect(await custody.submit(b, binding, archive)).toEqual({ kind: "released" });
    expect(state.status.persisted).toBe(true);
    custody.close();
  } finally { release([]); state.closed = true; channel.close(); globalThis.fetch = previous; setWorkerPostTestSink(null); }
});

test("cancellation respects custody and queued waiters can cancel without stealing it", async () => {
  const binding = { kind: "folder", dataClass: "persistedLocalOnly", path: "/tmp/exclusive-cancel" } as const;
  const channel = new BroadcastChannel(`custody-cancel-${crypto.randomUUID()}`);
  const state = newArtifactState({ documentId: "d", schema: "test.document", actor: "a", bindings: [binding], watchExternal: false } as never, "custody-cancel", channel, "client");
  const archive = encodeDocumentArchiveBytes({ parent_pack: new Uint8Array([1]), parent_spr: new Uint8Array([2]), members: [] });
  let release!: (rows: never[]) => void;
  const sealing = new Promise<never[]>(resolve => { release = resolve; });
  setWorkerPostTestSink(() => {});
  try {
    const custody = createFolderArchiveCustodyV1(state);
    expect(createFolderArchiveCustodyV1(state)).toBe(custody);
    const a = await custody.prepare("auto");
    const signal = new AbortController();
    const cancelledWaiter = custody.prepare("manual", signal.signal).then(() => "granted", () => "cancelled");
    signal.abort();
    expect(await cancelledWaiter).toBe("cancelled");
    await expect(persistFolderArchive(state, binding, archive)).rejects.toThrow("custody is held");
    expect(await custody.cancel("wrong")).toBe(false);
    let nextReady = false;
    const next = custody.prepare("manual").then(permit => { nextReady = true; return permit; });
    const retired = custody.cancel(a);
    const rejectedSubmit = custody.submit(a, binding, archive).then(() => "submitted", () => "refused");
    const duplicateCancel = custody.cancel(a);
    expect(nextReady).toBe(false);
    expect(await rejectedSubmit).toBe("refused");
    expect(await duplicateCancel).toBe(false);
    release([]);
    expect(await retired).toBe(true);
    const b = await next;
    expect(await custody.cancel(a)).toBe(false);
    expect(await custody.cancel(b)).toBe(true);
    expect(state.status.persisted).toBe(false);
    custody.close();
    await expect(custody.prepare("auto")).rejects.toThrow("closed");
  } finally { release([]); state.closed = true; channel.close(); setWorkerPostTestSink(null); }
});

test("closing refuses waiters but never detaches an in-flight write", async () => {
  const binding = { kind: "folder", dataClass: "persistedLocalOnly", path: "/tmp/exclusive-close" } as const;
  const channel = new BroadcastChannel(`custody-close-${crypto.randomUUID()}`);
  const state = newArtifactState({ documentId: "d", schema: "test.document", actor: "a", bindings: [binding], watchExternal: false } as never, "custody-close", channel, "client");
  const archive = encodeDocumentArchiveBytes({ parent_pack: new Uint8Array([1]), parent_spr: new Uint8Array([2]), members: [] });
  const previous = globalThis.fetch;
  let entered!: () => void, finish!: (response: Response) => void;
  const started = new Promise<void>(resolve => { entered = resolve; });
  const pending = new Promise<Response>(resolve => { finish = resolve; });
  setWorkerPostTestSink(() => {});
  globalThis.fetch = (async (_url: string, init?: RequestInit) => { if (init?.method !== "PUT") return new Response(null, { status: 204 }); entered(); return pending; }) as typeof fetch;
  try {
    const custody = createFolderArchiveCustodyV1(state), a = await custody.prepare("auto");
    const writing = custody.submit(a, binding, archive);
    await started;
    expect(await custody.cancel(a)).toBe(false);
    const waiting = custody.prepare("manual").then(() => "granted", () => "closed");
    custody.close();
    expect(await waiting).toBe("closed");
    finish(new Response(null, { status: 200 }));
    expect(await writing).toEqual({ kind: "closed" });
    expect(state.folderArchive).toEqual(archive);
  } finally { finish(new Response(null, { status: 200 })); state.closed = true; channel.close(); globalThis.fetch = previous; setWorkerPostTestSink(null); }
});

test("preparation waits for an already admitted seal before reserving coverage", async () => {
  const binding = { kind: "folder", dataClass: "persistedLocalOnly", path: "/tmp/exclusive-seal" } as const;
  const channel = new BroadcastChannel(`custody-seal-${crypto.randomUUID()}`);
  const state = newArtifactState({ documentId: "d", schema: "test.document", actor: "a", bindings: [binding], watchExternal: false } as never, "custody-seal", channel, "client");
  let release!: (rows: never[]) => void, ready = false;
  const sealing = new Promise<never[]>(resolve => { release = resolve; });
  setWorkerPostTestSink(() => {});
  try {
    trackSealingEdit(state, sealing);
    const custody = createFolderArchiveCustodyV1(state);
    const pending = custody.prepare("auto").then(permit => { ready = true; return permit; });
    await Promise.resolve();
    expect(ready).toBe(false);
    release([]);
    const permit = await pending;
    expect(ready).toBe(true);
    expect(await custody.cancel(permit)).toBe(true);
    custody.close();
  } finally { release([]); state.closed = true; channel.close(); setWorkerPostTestSink(null); }
});

test("hub settlement retains captured exact charges until cancellation", async () => {
  const folder = { kind: "folder", dataClass: "persistedLocalOnly", path: "/tmp/exclusive-hub" } as const;
  const hub = { kind: "hub", dataClass: "persistedShared", baseUrl: "http://localhost", spaceId: "s" } as const;
  const channel = new BroadcastChannel(`custody-hub-${crypto.randomUUID()}`);
  const state = newArtifactState({ documentId: "d", schema: "test.document", actor: "a", bindings: [folder, hub], watchExternal: false } as never, "custody-hub", channel, "client");
  const row = { id: "row" } as never;
  state.pendingMutations.push(row); state.outbox.push(row);
  state.exactLocalEnvelopes.set(row, { envelope: { mutation_id: "row" }, bytes: 7, messages: 1 } as never);
  state.pendingDocumentBackboneBytes = 7; state.pendingDocumentBackboneMessages = 1;
  setWorkerPostTestSink(() => {});
  try {
    const custody = createFolderArchiveCustodyV1(state), permit = await custody.prepare("auto");
    settleCommittedEnvelopes(state, ["row"]);
    expect(state.pendingMutations).toEqual([]);
    expect(state.exactLocalEnvelopes.get(row)).toBeDefined();
    expect(state.pendingDocumentBackboneBytes).toBe(7);
    expect(await custody.cancel(permit)).toBe(true);
    expect(state.exactLocalEnvelopes.get(row)).toBeUndefined();
    expect(state.pendingDocumentBackboneBytes).toBe(0);
    custody.close();
  } finally { state.closed = true; channel.close(); setWorkerPostTestSink(null); }
});

test("teardown and reentrant discard cannot release an in-flight capture", async () => {
  const folder = { kind: "folder", dataClass: "persistedLocalOnly", path: "/tmp/exclusive-retire" } as const;
  const channel = new BroadcastChannel(`custody-retire-${crypto.randomUUID()}`), key = `custody-retire-${crypto.randomUUID()}`;
  const state = newArtifactState({ documentId: "d", schema: "test.document", actor: "a", bindings: [folder], watchExternal: false } as never, key, channel, "client");
  const row = { id: "row" } as never;
  state.pendingMutations.push(row); state.exactLocalEnvelopes.set(row, { envelope: { mutation_id: "row" }, bytes: 7, messages: 1 } as never);
  state.pendingDocumentBackboneBytes = 7; state.pendingDocumentBackboneMessages = 1; artifacts.set(key, state);
  const archive = encodeDocumentArchiveBytes({ parent_pack: new Uint8Array([1]), parent_spr: new Uint8Array([2]), members: [] });
  const previous = globalThis.fetch;
  let entered!: () => void, finish!: (response: Response) => void, discarded = false;
  const started = new Promise<void>(resolve => { entered = resolve; }), pending = new Promise<Response>(resolve => { finish = resolve; });
  setWorkerPostTestSink(() => {});
  globalThis.fetch = (async (_url: string, init?: RequestInit) => { if (init?.method !== "PUT") return new Response(null, { status: 204 }); entered(); return pending; }) as typeof fetch;
  try {
    const custody = createFolderArchiveCustodyV1(state), permit = await custody.prepare("auto");
    const writing = custody.submit(permit, folder, archive);
    await started;
    const discard = Promise.resolve(discardUnsavedEdits(state)).then(() => { discarded = true; });
    await Promise.resolve();
    expect(discarded).toBe(false);
    closeArtifactRuntime(key);
    expect(state.exactLocalEnvelopes.get(row)).toBeDefined();
    expect(state.pendingDocumentBackboneBytes).toBe(7);
    finish(new Response(null, { status: 200 }));
    expect(await writing).toEqual({ kind: "closed" });
    await discard;
    expect(state.pendingDocumentBackboneBytes).toBe(0);
    expect(state.exactLocalEnvelopes.get(row)).toBeUndefined();
  } finally { finish(new Response(null, { status: 200 })); if (!state.closed) { state.closed = true; channel.close(); } globalThis.fetch = previous; setWorkerPostTestSink(null); }
});

test("captured local-only conversion retains charge and exact metadata until retirement", async () => {
  const folder = { kind: "folder", dataClass: "persistedLocalOnly", path: "/tmp/exclusive-withhold" } as const;
  const hub = { kind: "hub", dataClass: "persistedShared", baseUrl: "http://localhost", spaceId: "s" } as const;
  const channel = new BroadcastChannel(`custody-local-${crypto.randomUUID()}`);
  const state = newArtifactState({ documentId: "d", schema: "test.document", actor: "a", bindings: [folder, hub], watchExternal: false } as never, "custody-local", channel, "client");
  const row = { id: "row" } as never;
  const exact = { mutation_id: "row", document_id: "d", actor: "a", dependencies: ["held"], observed: null, target: [], diff: { schema: "test.diff", payload: new Uint8Array([1]) }, inverse: { schema: "test.diff", payload: new Uint8Array([0]) }, timestamp: { actor: 1n, physical_ms: 1n, logical: 0n }, transaction: null, verb: null, line: null };
  state.pendingMutations.push(row); state.exactLocalEnvelopes.set(row, { envelope: exact, bytes: 7, messages: 1 } as never);
  state.pendingDocumentBackboneBytes = 7; state.pendingDocumentBackboneMessages = 1; state.localOnly.set("held", {} as never);
  setWorkerPostTestSink(() => {});
  try {
    const custody = createFolderArchiveCustodyV1(state), permit = await custody.prepare("auto");
    withholdUnshareable(state, [row]);
    expect(state.localOnly.has("row")).toBe(true);
    expect(state.pendingDocumentBackboneBytes).toBe(7);
    expect(state.exactLocalEnvelopes.get(row)?.bytes).toBe(7);
    expect(await custody.cancel(permit)).toBe(true);
    expect(state.pendingDocumentBackboneBytes).toBe(0);
    expect(state.exactLocalEnvelopes.get(row)?.envelope).toBe(exact);
    expect(state.exactLocalEnvelopes.get(row)?.bytes).toBe(0);
    custody.close();
  } finally { state.closed = true; channel.close(); setWorkerPostTestSink(null); }
});

test("refused retirement retains the same capture until its owner retries", async () => {
  const folder = { kind: "folder", dataClass: "persistedLocalOnly", path: "/tmp/exclusive-ledger-fault" } as const;
  const hub = { kind: "hub", dataClass: "persistedShared", baseUrl: "http://localhost", spaceId: "s" } as const;
  const channel = new BroadcastChannel(`custody-fault-${crypto.randomUUID()}`);
  const state = newArtifactState({ documentId: "d", schema: "test.document", actor: "a", bindings: [folder, hub], watchExternal: false } as never, "custody-fault", channel, "client");
  const row = { id: "row" } as never;
  state.pendingMutations.push(row); state.outbox.push(row);
  state.exactLocalEnvelopes.set(row, { envelope: { mutation_id: "row" }, bytes: 7, messages: 1 } as never);
  state.pendingDocumentBackboneBytes = 7; state.pendingDocumentBackboneMessages = 1;
  let refuse = true;
  bindDurableOutbox(state, { remove: () => { if (refuse) throw new Error("retirement refused"); } } as never);
  setWorkerPostTestSink(() => {});
  try {
    const custody = createFolderArchiveCustodyV1(state), permit = await custody.prepare("auto");
    settleCommittedEnvelopes(state, ["row"]);
    let nextReady = false;
    const next = custody.prepare("manual").then(value => { nextReady = true; return value; });
    await expect(custody.cancel(permit)).rejects.toThrow("retirement refused");
    expect(state.exactLocalEnvelopes.get(row)).toBeDefined();
    expect(state.pendingDocumentBackboneBytes).toBe(7);
    expect(nextReady).toBe(false);
    refuse = false;
    expect(await custody.cancel(permit)).toBe(true);
    expect(state.pendingDocumentBackboneBytes).toBe(0);
    const second = await next;
    expect(await custody.cancel(second)).toBe(true);
    custody.close();
  } finally { state.closed = true; channel.close(); setWorkerPostTestSink(null); }
});

test("a failed prepare publication gives back its exact capture", async () => {
  const folder = { kind: "folder", dataClass: "persistedLocalOnly", path: "/tmp/exclusive-prepare-fault" } as const;
  const channel = new BroadcastChannel(`custody-publish-${crypto.randomUUID()}`);
  const state = newArtifactState({ documentId: "d", schema: "test.document", actor: "a", bindings: [folder], watchExternal: false } as never, "custody-publish", channel, "client");
  const row = { id: "row" } as never;
  state.pendingMutations.push(row); state.exactLocalEnvelopes.set(row, { envelope: { mutation_id: "row" }, bytes: 7, messages: 1 } as never);
  state.pendingDocumentBackboneBytes = 7; state.pendingDocumentBackboneMessages = 1;
  try {
    const custody = createFolderArchiveCustodyV1(state);
    setWorkerPostTestSink(() => { throw new Error("publication refused"); });
    await expect(custody.prepare("auto")).rejects.toThrow("publication refused");
    expect(state.exactLocalEnvelopes.get(row)?.capturePermit).toBeUndefined();
    expect(state.pendingDocumentBackboneBytes).toBe(7);
    setWorkerPostTestSink(() => {});
    const permit = await custody.prepare("auto");
    expect(await custody.cancel(permit)).toBe(true);
    custody.close();
  } finally { state.closed = true; channel.close(); setWorkerPostTestSink(null); }
});

test("external divergence blocks rather than requesting an immediate retry", async () => {
  const folder = { kind: "folder", dataClass: "persistedLocalOnly", path: "/tmp/exclusive-divergence" } as const;
  const channel = new BroadcastChannel(`custody-divergence-${crypto.randomUUID()}`);
  const state = newArtifactState({ documentId: "d", schema: "test.document", actor: "a", bindings: [folder], watchExternal: false } as never, "custody-divergence", channel, "client");
  const archive = encodeDocumentArchiveBytes({ parent_pack: new Uint8Array([1]), parent_spr: new Uint8Array([2]), members: [] });
  const other = encodeDocumentArchiveBytes({ parent_pack: new Uint8Array([3]), parent_spr: new Uint8Array([4]), members: [] });
  const previous = globalThis.fetch;
  state.folderArchive = archive;
  setWorkerPostTestSink(() => {});
  globalThis.fetch = (async () => new Response(other, { status: 200 })) as typeof fetch;
  try {
    const custody = createFolderArchiveCustodyV1(state), permit = await custody.prepare("auto");
    expect(await custody.submit(permit, folder, archive)).toEqual({ kind: "blocked" });
    expect(state.status.writeFailure?.code).toBe("external-divergence");
    expect(state.status.persisted).toBe(false);
    custody.close();
  } finally { state.closed = true; channel.close(); globalThis.fetch = previous; setWorkerPostTestSink(null); }
});

test("an abort during prepare publication cannot strand a permit", async () => {
  const folder = { kind: "folder", dataClass: "persistedLocalOnly", path: "/tmp/exclusive-publish-abort" } as const;
  const channel = new BroadcastChannel(`custody-abort-${crypto.randomUUID()}`);
  const state = newArtifactState({ documentId: "d", schema: "test.document", actor: "a", bindings: [folder], watchExternal: false } as never, "custody-abort", channel, "client");
  const row = { id: "row" } as never, abort = new AbortController();
  state.pendingMutations.push(row); state.exactLocalEnvelopes.set(row, { envelope: { mutation_id: "row" }, bytes: 7, messages: 1 } as never);
  state.pendingDocumentBackboneBytes = 7; state.pendingDocumentBackboneMessages = 1;
  try {
    const custody = createFolderArchiveCustodyV1(state);
    setWorkerPostTestSink(() => abort.abort());
    await expect(custody.prepare("auto", abort.signal)).rejects.toThrow("cancelled");
    expect(state.exactLocalEnvelopes.get(row)?.capturePermit).toBeUndefined();
    setWorkerPostTestSink(() => {});
    const permit = await custody.prepare("auto");
    expect(await custody.cancel(permit)).toBe(true);
    custody.close();
  } finally { state.closed = true; channel.close(); setWorkerPostTestSink(null); }
});

test("a document closed during prepare publication is never acknowledged", async () => {
  const folder = { kind: "folder", dataClass: "persistedLocalOnly", path: "/tmp/exclusive-publish-close" } as const;
  const channel = new BroadcastChannel(`custody-close-publish-${crypto.randomUUID()}`), key = `custody-close-publish-${crypto.randomUUID()}`;
  const state = newArtifactState({ documentId: "d", schema: "test.document", actor: "a", bindings: [folder], watchExternal: false } as never, key, channel, "client");
  const row = { id: "row" } as never;
  state.pendingMutations.push(row); state.exactLocalEnvelopes.set(row, { envelope: { mutation_id: "row" }, bytes: 7, messages: 1 } as never);
  state.pendingDocumentBackboneBytes = 7; state.pendingDocumentBackboneMessages = 1; artifacts.set(key, state);
  try {
    const custody = createFolderArchiveCustodyV1(state);
    setWorkerPostTestSink(() => closeArtifactRuntime(key));
    await expect(custody.prepare("auto")).rejects.toThrow("closed");
    expect(state.exactLocalEnvelopes.get(row)).toBeUndefined();
    expect(state.pendingDocumentBackboneBytes).toBe(0);
  } finally { if (!state.closed) { state.closed = true; channel.close(); } setWorkerPostTestSink(null); }
});
