import { Database } from "bun:sqlite";
import { DOCUMENT_BACKBONE_RETENTION_LIMITS } from "@semio-tech/framework-replication";
import retiredCapacity from "./🧫️folder-capture-retired-capacity.json" with { type: "json" };
import { expect, test } from "bun:test";
import { encodeBackboneWorkerRequest, decodeBackboneWorkerRequest, encodeBackboneWorkerResponse, decodeBackboneWorkerResponse } from "../../../../../../../🧰️framework/🔨️modules/🛰️backbone/🧱️worker-wire/🟦️.ts";
import { encodeDocumentArchiveBytes } from "../../../../../../../🧰️framework/🔨️modules/🪢️wire-contracts/📦️archive/🟦️.ts";
import { newArtifactState } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/♻️artifact-lifecycle/🟦️.ts";
import { artifacts, setWorkerPostTestSink } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧾️document-state/🟦️.ts";
import { handleFolderCaptureV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📁️folder/🔐️capture/🟦️.ts";
import { bindDurableOutbox } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📮️hub-outbox/🟦️.ts";
import { settleCommittedEnvelopes } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧮️hub-ack/🟦️.ts";
import { documentRuntimeKeyV1 } from "@semio-tech/framework/backbone";
const clientInstanceId = "4e8d77f5-0b78-43c6-ae82-0cd9d0664e53";
const a = "c367142d1c374036851004aece0b59b4", b = "fa24fe8144124675a56213b4d337d444";
const folder = { kind: "folder", dataClass: "persistedLocalOnly", path: "/tmp/capture-wire" } as const;
const archive = encodeDocumentArchiveBytes({ parent_pack: new Uint8Array([1]), parent_spr: new Uint8Array([2]), members: [] });
test("the real worker correlates a waiter, cancellation, permit and terminal write over its codecs", async () => {
  const channel = new BroadcastChannel(`capture-wire-${crypto.randomUUID()}`);
  const state = newArtifactState({ documentId: "d", schema: "test.document", actor: "a", bindings: [folder], watchExternal: false } as never, "capture-wire", channel, clientInstanceId);
  artifacts.set("capture-wire", state);
  const replies: any[] = [], previous = globalThis.fetch;
  setWorkerPostTestSink(value => replies.push(decodeBackboneWorkerResponse(encodeBackboneWorkerResponse(value))));
  globalThis.fetch = (async (_url: string, init?: RequestInit) => new Response(null, { status: init?.method === "PUT" ? 200 : 204 })) as typeof fetch;
  const send = (request: unknown) => handleFolderCaptureV1(decodeBackboneWorkerRequest(encodeBackboneWorkerRequest(request as never)) as never);
  try {
    await send({ kind: "folder-capture-prepare", documentId: "d", clientInstanceId, requestId: a, source: "auto" });
    const ready = replies.find(value => value.kind === "folder-capture-prepared" && value.requestId === a);
    expect(ready?.outcome).toBe("ready");
    const waiting = send({ kind: "folder-capture-prepare", documentId: "d", clientInstanceId, requestId: b, source: "manual" });
    await Promise.resolve();
    expect(replies.some(value => value.kind === "folder-capture-prepared" && value.requestId === b)).toBe(false);
    await send({ kind: "folder-capture-cancel", documentId: "d", clientInstanceId, requestId: b });
    await waiting;
    expect(replies.find(value => value.kind === "folder-capture-cancelled" && value.requestId === b)?.outcome).toBe("cancelled");
    await send({ kind: "folder-capture-submit", documentId: "d", clientInstanceId, requestId: a, permitId: "e8bd2820-4011-4059-9b0f-79148139c867", archive });
    expect(replies.find(value => value.kind === "folder-capture-terminal" && value.requestId === a)?.result.kind).toBe("unavailable");
    await send({ kind: "folder-capture-submit", documentId: "d", clientInstanceId, requestId: a, permitId: ready.permitId, archive });
    expect(replies.filter(value => value.kind === "folder-capture-terminal" && value.requestId === a).at(-1)?.result.kind).toBe("released");
    expect(state.folderArchive).toEqual(archive);
  } finally { state.closed = true; state.docAbort.abort(); artifacts.delete("capture-wire"); channel.close(); globalThis.fetch = previous; setWorkerPostTestSink(null); }
});

test("the mux retains original cancellation through a replacement", async () => {
  process.env.VITEST = "true";
  const { documentWorkerTestDependenciesV1 } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🟦️.ts");
  const deps = documentWorkerTestDependenciesV1();
  const channel = new BroadcastChannel(`capture-replace-${crypto.randomUUID()}`);
  const state = newArtifactState({ documentId: "d", schema: "test.document", actor: "a", bindings: [folder], watchExternal: false } as never, "capture-replace", channel, clientInstanceId);
  artifacts.set("capture-replace", state);
  const replies: any[] = [];
  setWorkerPostTestSink(value => replies.push(value));
  const key = deps.documentRuntimeKeyV1({ kind: "local", documentId: "d" });
  deps.documentExecutionOwners.set(key, { owner: "typescript", documentId: "d", clientInstanceId });
  try {
    deps.dispatchBackboneWorkerRequest({ kind: "folder-capture-prepare", documentId: "d", clientInstanceId, requestId: a, source: "auto" }, null);
    await new Promise(resolve => setTimeout(resolve, 0));
    expect(replies.find(x => x.kind === "folder-capture-prepared")?.outcome).toBe("ready");
    state.closed = true; state.docAbort.abort();
    const replacementClient = "e8bd2820-4011-4059-9b0f-79148139c867";
    const replacement = newArtifactState({ documentId: "d", schema: "test.document", actor: "a", bindings: [folder], watchExternal: false } as never, key, channel, replacementClient);
    artifacts.set(key, replacement);
    deps.documentExecutionOwners.set(key, { owner: "typescript", documentId: "d", clientInstanceId: replacementClient });
    await new Promise(resolve => setTimeout(resolve, 0));
    deps.dispatchBackboneWorkerRequest({ kind: "folder-capture-cancel", documentId: "d", clientInstanceId: replacementClient, requestId: a }, null);
    deps.dispatchBackboneWorkerRequest({ kind: "folder-capture-cancel", documentId: "d", clientInstanceId, requestId: a }, null);
    await new Promise(resolve => setTimeout(resolve, 0));
    expect(replies.find(x => x.kind === "folder-capture-cancelled" && x.clientInstanceId === replacementClient)?.outcome).toBe("unavailable");
    expect(replies.find(x => x.kind === "folder-capture-cancelled" && x.clientInstanceId === clientInstanceId)?.outcome).toBe("cancelled");
    replacement.closed = true; replacement.docAbort.abort();
  } finally { state.closed = true; state.docAbort.abort(); artifacts.delete("capture-replace"); artifacts.delete(key); deps.documentExecutionOwners.delete(key); channel.close(); setWorkerPostTestSink(null); }
});

test("the mux retains an in-flight writer through close until its real terminal", async () => {
  process.env.VITEST = "true";
  const { documentWorkerTestDependenciesV1 } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🟦️.ts");
  const deps = documentWorkerTestDependenciesV1(), channel = new BroadcastChannel(`capture-drain-${crypto.randomUUID()}`);
  const state = newArtifactState({ documentId: "d", schema: "test.document", actor: "a", bindings: [folder], watchExternal: false } as never, "capture-drain", channel, clientInstanceId);
  artifacts.set("capture-drain", state);
  const replies: any[] = [], previous = globalThis.fetch, key = deps.documentRuntimeKeyV1({ kind: "local", documentId: "d" });
  let release!: () => void, entered!: () => void;
  const gate = new Promise<void>(resolve => { release = resolve; }), started = new Promise<void>(resolve => { entered = resolve; });
  setWorkerPostTestSink(value => replies.push(value));
  globalThis.fetch = (async (_url: string, init?: RequestInit) => { if (init?.method === "PUT") { entered(); await gate; return new Response(null, { status: 200 }); } return new Response(null, { status: 204 }); }) as typeof fetch;
  deps.documentExecutionOwners.set(key, { owner: "typescript", documentId: "d", clientInstanceId });
  try {
    deps.dispatchBackboneWorkerRequest({ kind: "folder-capture-prepare", documentId: "d", clientInstanceId, requestId: a, source: "auto" }, null);
    await new Promise(resolve => setTimeout(resolve, 0));
    const ready = replies.find(x => x.kind === "folder-capture-prepared");
    expect(ready?.outcome).toBe("ready");
    deps.dispatchBackboneWorkerRequest({ kind: "folder-capture-submit", documentId: "d", clientInstanceId, requestId: a, permitId: ready.permitId, archive }, null);
    await started;
    deps.dispatchBackboneWorkerRequest({ kind: "folder-capture-submit", documentId: "d", clientInstanceId, requestId: a, permitId: ready.permitId, archive }, null);
    await new Promise(resolve => setTimeout(resolve, 0));
    expect(replies.some(x => x.kind === "folder-capture-terminal")).toBe(false);
    state.closed = true; state.docAbort.abort(); deps.documentExecutionOwners.delete(key);
    deps.dispatchBackboneWorkerRequest({ kind: "folder-capture-cancel", documentId: "d", clientInstanceId, requestId: a }, null);
    await new Promise(resolve => setTimeout(resolve, 0));
    expect(replies.some(x => x.kind === "folder-capture-cancelled" || x.kind === "folder-capture-terminal")).toBe(false);
    release();
    await new Promise(resolve => setTimeout(resolve, 10));
    expect(replies.find(x => x.kind === "folder-capture-terminal")?.result.kind).toBe("closed");
    expect(replies.find(x => x.kind === "folder-capture-cancelled")?.outcome).toBe("cancelled");
  } finally { release(); state.closed = true; state.docAbort.abort(); artifacts.delete("capture-drain"); deps.documentExecutionOwners.delete(key); channel.close(); globalThis.fetch = previous; setWorkerPostTestSink(null); }
});

test("a refused retirement is not acknowledged and retries the original permit", async () => {
  const channel = new BroadcastChannel(`capture-retirement-${crypto.randomUUID()}`);
  const hub = { kind: "hub", dataClass: "persistedShared", baseUrl: "http://localhost", spaceId: "s" } as const;
  const state = newArtifactState({ documentId: "d", schema: "test.document", actor: "a", bindings: [folder, hub], watchExternal: false } as never, "capture-retirement", channel, clientInstanceId);
  const key = documentRuntimeKeyV1({ kind: "hub", dataClass: "persistedShared", spaceId: "s", documentId: "d" });
  artifacts.set(key, state);
  const row = { id: "row" } as never, replies: any[] = [];
  state.pendingMutations.push(row); state.outbox.push(row);
  state.exactLocalEnvelopes.set(row, { envelope: { mutation_id: "row" }, bytes: 7, messages: 1 } as never);
  state.pendingDocumentBackboneBytes = 7; state.pendingDocumentBackboneMessages = 1;
  let refuse = true;
  bindDurableOutbox(state, { remove: () => { if (refuse) throw new Error("retirement refused"); } } as never);
  setWorkerPostTestSink(value => replies.push(value));
  const owner = { documentId: "d", spaceId: "s", clientInstanceId, requestId: a };
  try {
    await handleFolderCaptureV1({ kind: "folder-capture-prepare", ...owner, source: "auto" });
    expect(replies.find(x => x.kind === "folder-capture-prepared")?.outcome).toBe("ready");
    settleCommittedEnvelopes(state, ["row"]);
    await handleFolderCaptureV1({ kind: "folder-capture-cancel", ...owner });
    expect(replies.find(x => x.kind === "folder-capture-cancelled")?.outcome).toBe("retained");
    expect(state.pendingDocumentBackboneBytes).toBe(7);
    refuse = false;
    await handleFolderCaptureV1({ kind: "folder-capture-cancel", ...owner });
    expect(replies.filter(x => x.kind === "folder-capture-cancelled").at(-1)?.outcome).toBe("cancelled");
    expect(state.pendingDocumentBackboneBytes).toBe(0);
  } finally { state.closed = true; state.docAbort.abort(); artifacts.delete(key); channel.close(); setWorkerPostTestSink(null); }
});


test("retired original routes cannot fill the worker's active capture capacity", async () => {
  const db = new Database(":memory:");
  db.exec("create table captures (ordinal integer primary key, retired integer not null)");
  const old: { documentId: string; clientInstanceId: string; requestId: string }[] = [];
  const replies: any[] = [];
  setWorkerPostTestSink(value => replies.push(value));
  try {
    expect(retiredCapacity.completedCaptures).toBe(DOCUMENT_BACKBONE_RETENTION_LIMITS.maximumMessages);
    for (let ordinal = 0; ordinal <= retiredCapacity.completedCaptures; ordinal++) {
      const owner = { documentId: "d", clientInstanceId: crypto.randomUUID(), requestId: crypto.randomUUID().replaceAll("-", "") };
      const channel = new BroadcastChannel(`capture-budget-${owner.clientInstanceId}`);
      const state = newArtifactState({ documentId: "d", schema: "test.document", actor: "a", bindings: [folder], watchExternal: false } as never, "capture-budget", channel, owner.clientInstanceId);
      artifacts.set("capture-budget", state);
      old.push(owner);
      try {
        await handleFolderCaptureV1({ kind: "folder-capture-prepare", ...owner, source: "auto" });
        const admitted = db.query<{ count: number }, []>("select count(*) as count from captures where retired=0").get()!.count;
        expect(admitted).toBe(0);
        const decision = replies.findLast(row => row.kind === "folder-capture-prepared" && row.requestId === owner.requestId);
        expect(decision?.outcome).toBe(retiredCapacity.newCapture);
        db.run("insert into captures values (?, 0)", [ordinal]);
      } finally {
        state.closed = true; state.docAbort.abort();
        artifacts.delete("capture-budget"); channel.close();
        await new Promise(resolve => setTimeout(resolve, 0));
        db.run("update captures set retired=1 where ordinal=?", [ordinal]);
      }
    }
    await handleFolderCaptureV1({ kind: "folder-capture-cancel", ...old[0]! });
    await handleFolderCaptureV1({ kind: "folder-capture-cancel", ...old.at(-1)! });
    expect(replies.findLast(row => row.kind === "folder-capture-cancelled" && row.requestId === old[0]!.requestId)?.outcome).toBe(retiredCapacity.unownedCancellation);
    expect(replies.findLast(row => row.kind === "folder-capture-cancelled" && row.requestId === old.at(-1)!.requestId)?.outcome).toBe(retiredCapacity.retiredCancellation);
  } finally {
    for (const owner of old) await handleFolderCaptureV1({ kind: "folder-capture-cancel", ...owner });
    db.close(); setWorkerPostTestSink(null);
  }
});

test("retired route pressure preserves an older submitted writer until its exact terminal", async () => {
  const db = new Database(":memory:");
  db.exec("create table captures (ordinal integer primary key, retired integer not null)");
  db.run("insert into captures values (-1, 0)");
  const owner = { documentId: "live", clientInstanceId, requestId: a };
  const channel = new BroadcastChannel(`capture-live-${crypto.randomUUID()}`);
  const state = newArtifactState({ documentId: owner.documentId, schema: "test.document", actor: "a", bindings: [folder], watchExternal: false } as never, "capture-live", channel, clientInstanceId);
  artifacts.set("capture-live", state);
  const replies: any[] = [], old: typeof owner[] = [], previous = globalThis.fetch;
  let release!: () => void, entered!: () => void, pending: Promise<void> | undefined;
  const gate = new Promise<void>(resolve => { release = resolve; }), started = new Promise<void>(resolve => { entered = resolve; });
  setWorkerPostTestSink(value => replies.push(value));
  globalThis.fetch = (async (_url: string, init?: RequestInit) => { if (init?.method === "PUT") { entered(); await gate; return new Response(null, { status: 200 }); } return new Response(null, { status: 204 }); }) as typeof fetch;
  try {
    await handleFolderCaptureV1({ kind: "folder-capture-prepare", ...owner, source: "auto" });
    const ready = replies.find(row => row.kind === "folder-capture-prepared" && row.requestId === owner.requestId);
    expect(ready?.outcome).toBe(retiredCapacity.newCapture);
    pending = handleFolderCaptureV1({ kind: "folder-capture-submit", ...owner, permitId: ready.permitId, archive });
    await started;
    for (let ordinal = 0; ordinal < retiredCapacity.completedCaptures; ordinal++) {
      const retired = { documentId: "d", clientInstanceId: crypto.randomUUID(), requestId: crypto.randomUUID().replaceAll("-", "") };
      const retiredChannel = new BroadcastChannel(`capture-budget-${retired.clientInstanceId}`);
      const retiredState = newArtifactState({ documentId: "d", schema: "test.document", actor: "a", bindings: [folder], watchExternal: false } as never, "capture-budget", retiredChannel, retired.clientInstanceId);
      artifacts.set("capture-budget", retiredState); old.push(retired);
      try {
        if (db.query<{ count: number }, []>("select count(*) as count from captures").get()!.count >= retiredCapacity.completedCaptures) db.run("delete from captures where ordinal = (select min(ordinal) from captures where retired=1)");
        await handleFolderCaptureV1({ kind: "folder-capture-prepare", ...retired, source: "auto" });
        expect(replies.findLast(row => row.kind === "folder-capture-prepared" && row.requestId === retired.requestId)?.outcome).toBe(retiredCapacity.newCapture);
        db.run("insert into captures values (?, 0)", [ordinal]);
      } finally {
        retiredState.closed = true; retiredState.docAbort.abort(); artifacts.delete("capture-budget"); retiredChannel.close();
        await new Promise(resolve => setTimeout(resolve, 0));
        db.run("update captures set retired=1 where ordinal=?", [ordinal]);
      }
    }
    expect(db.query<{ count: number }, []>("select count(*) as count from captures where ordinal=-1 and retired=0").get()!.count).toBe(1);
    expect(db.query<{ count: number }, []>("select count(*) as count from captures where ordinal=0").get()!.count).toBe(0);
    expect(replies.some(row => row.kind === "folder-capture-terminal" && row.requestId === owner.requestId)).toBe(false);
    await handleFolderCaptureV1({ kind: "folder-capture-cancel", ...old[0]! });
    await handleFolderCaptureV1({ kind: "folder-capture-cancel", ...old.at(-1)! });
    expect(replies.findLast(row => row.kind === "folder-capture-cancelled" && row.requestId === old[0]!.requestId)?.outcome).toBe(retiredCapacity.unownedCancellation);
    expect(replies.findLast(row => row.kind === "folder-capture-cancelled" && row.requestId === old.at(-1)!.requestId)?.outcome).toBe(retiredCapacity.retiredCancellation);
    release(); await pending;
    const terminal = replies.filter(row => row.kind === "folder-capture-terminal" && row.requestId === owner.requestId);
    expect(terminal).toHaveLength(1);
    expect(terminal[0]).toMatchObject({ ...owner, permitId: ready.permitId, result: { kind: retiredCapacity.writerTerminal } });
    expect(state.folderArchive).toEqual(archive);
  } finally {
    release(); if (pending) await pending;
    for (const retired of old) await handleFolderCaptureV1({ kind: "folder-capture-cancel", ...retired });
    state.closed = true; state.docAbort.abort(); artifacts.delete("capture-live"); channel.close(); globalThis.fetch = previous; db.close(); setWorkerPostTestSink(null);
  }
});
