import { expect, test } from "bun:test";
import { encodeBackboneWorkerResponse, decodeBackboneWorkerRequest } from "../../../../../../../🧰️framework/🔨️modules/🛰️backbone/🧱️worker-wire/🟦️.ts";
import { encodeDocumentArchiveBytes } from "../../../../../../../🧰️framework/🔨️modules/🪢️wire-contracts/📦️archive/🟦️.ts";
import { newArtifactState } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/♻️artifact-lifecycle/🟦️.ts";
import { artifacts, setWorkerPostTestSink } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧾️document-state/🟦️.ts";
import { handleFolderCaptureV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📁️folder/🔐️capture/🟦️.ts";
import { beginFolderArchiveCaptureV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗄️shell-uri-documents/🔸️open-document/🔏️archive-owner/📡️capture.ts";
import { persistFolderArchive } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📁️folder/✍️write/🟦️.ts";
const clientInstanceId = "4e8d77f5-0b78-43c6-ae82-0cd9d0664e53";
const folder = { kind: "folder", dataClass: "persistedLocalOnly", path: "/tmp/capture-client" } as const;
const archive = encodeDocumentArchiveBytes({ parent_pack: new Uint8Array([1]), parent_spr: new Uint8Array([2]), members: [] });
class WorkerDouble extends EventTarget {
  postMessage(message: { wire: Uint8Array }): void { queueMicrotask(() => void handleFolderCaptureV1(decodeBackboneWorkerRequest(message.wire) as never)); }
  answer(value: unknown): void { const wire = encodeBackboneWorkerResponse(value as never); queueMicrotask(() => this.dispatchEvent(new MessageEvent("message", { data: { wire } }))); }
}
test("host client preserves the exact lease across real worker prepare, cancel and terminal", async () => {
  const channel = new BroadcastChannel(`capture-client-${crypto.randomUUID()}`);
  const state = newArtifactState({ documentId: "d", schema: "test.document", actor: "a", bindings: [folder], watchExternal: false } as never, "capture-client", channel, clientInstanceId);
  artifacts.set("capture-client", state);
  const worker = new WorkerDouble(), previous = globalThis.fetch;
  setWorkerPostTestSink(value => worker.answer(value));
  globalThis.fetch = (async (_url: string, init?: RequestInit) => new Response(null, { status: init?.method === "PUT" ? 200 : 204 })) as typeof fetch;
  let current = true;
  try {
    const begin = await beginFolderArchiveCaptureV1(worker as never, { documentId: "d", clientInstanceId }, "auto", () => current, []);
    expect(begin.kind).toBe("ready");
    if (begin.kind !== "ready") return;
    current = false;
    expect(await begin.capture.submit(archive)).toBeNull();
    current = true;
    const second = await beginFolderArchiveCaptureV1(worker as never, { documentId: "d", clientInstanceId }, "manual", () => current, []);
    expect(second.kind).toBe("ready");
    if (second.kind !== "ready") return;
    const write = second.capture.submit(archive);
    expect(await second.capture.submit(archive)).toBeNull();
    expect(await write).toEqual({ kind: "released" });
    expect(state.folderArchive).toEqual(archive);
  } finally { state.closed = true; state.docAbort.abort(); artifacts.delete("capture-client"); channel.close(); globalThis.fetch = previous; setWorkerPostTestSink(null); }
});

test("aborting an admitted capture retires it before a replacement prepares", async () => {
  const channel = new BroadcastChannel(`capture-abort-${crypto.randomUUID()}`);
  const state = newArtifactState({ documentId: "d", schema: "test.document", actor: "a", bindings: [folder], watchExternal: false } as never, "capture-abort", channel, clientInstanceId);
  artifacts.set("capture-abort", state);
  const worker = new WorkerDouble(), abort = new AbortController();
  setWorkerPostTestSink(value => worker.answer(value));
  try {
    const first = await beginFolderArchiveCaptureV1(worker as never, { documentId: "d", clientInstanceId }, "auto", () => true, [abort.signal]);
    expect(first.kind).toBe("ready");
    abort.abort();
    await new Promise(resolve => setTimeout(resolve, 10));
    const next = await beginFolderArchiveCaptureV1(worker as never, { documentId: "d", clientInstanceId }, "manual", () => true, []);
    expect(next.kind).toBe("ready");
    if (next.kind === "ready") expect(await next.capture.cancel()).toBe(true);
  } finally { state.closed = true; state.docAbort.abort(); artifacts.delete("capture-abort"); channel.close(); setWorkerPostTestSink(null); }
});

test("auto retry yields to an already waiting manual capture", async () => {
  const channel = new BroadcastChannel(`capture-fair-${crypto.randomUUID()}`);
  const state = newArtifactState({ documentId: "d", schema: "test.document", actor: "a", bindings: [folder], watchExternal: false } as never, "capture-fair", channel, clientInstanceId);
  artifacts.set("capture-fair", state);
  const worker = new WorkerDouble(), previous = globalThis.fetch;
  let puts = 0;
  setWorkerPostTestSink(value => worker.answer(value));
  globalThis.fetch = (async (_url: string, init?: RequestInit) => new Response(null, { status: init?.method === "PUT" ? (++puts === 1 ? 507 : 200) : 204 })) as typeof fetch;
  try {
    const auto = await beginFolderArchiveCaptureV1(worker as never, { documentId: "d", clientInstanceId }, "auto", () => true, []);
    expect(auto.kind).toBe("ready");
    if (auto.kind !== "ready") return;
    const manual = beginFolderArchiveCaptureV1(worker as never, { documentId: "d", clientInstanceId }, "manual", () => true, []);
    await Promise.resolve();
    expect((await auto.capture.submit(archive))?.kind).toBe("reschedule");
    const admitted = await manual;
    expect(admitted.kind).toBe("ready");
    if (admitted.kind === "ready") expect((await admitted.capture.submit(archive))?.kind).toBe("released");
    expect(puts).toBe(2);
  } finally { state.closed = true; state.docAbort.abort(); artifacts.delete("capture-fair"); channel.close(); globalThis.fetch = previous; setWorkerPostTestSink(null); }
});

test("a draining legacy write yields a retryable busy admission", async () => {
  const channel = new BroadcastChannel(`capture-legacy-${crypto.randomUUID()}`);
  const state = newArtifactState({ documentId: "d", schema: "test.document", actor: "a", bindings: [folder], watchExternal: false } as never, "capture-legacy", channel, clientInstanceId);
  artifacts.set("capture-legacy", state);
  const worker = new WorkerDouble(), previous = globalThis.fetch;
  let release!: () => void, entered!: () => void;
  const gate = new Promise<void>(resolve => { release = resolve; }), started = new Promise<void>(resolve => { entered = resolve; });
  setWorkerPostTestSink(value => worker.answer(value));
  globalThis.fetch = (async (_url: string, init?: RequestInit) => { if (init?.method === "PUT") { entered(); await gate; return new Response(null, { status: 200 }); } return new Response(null, { status: 204 }); }) as typeof fetch;
  try {
    const write = persistFolderArchive(state, state.config.bindings[0] as never, archive);
    await started;
    expect((await beginFolderArchiveCaptureV1(worker as never, { documentId: "d", clientInstanceId }, "auto", () => true, [])).kind).toBe("busy");
    release(); await write;
    const admitted = await beginFolderArchiveCaptureV1(worker as never, { documentId: "d", clientInstanceId }, "auto", () => true, []);
    expect(admitted.kind).toBe("ready");
    if (admitted.kind === "ready") expect(await admitted.capture.cancel()).toBe(true);
  } finally { release(); state.closed = true; state.docAbort.abort(); artifacts.delete("capture-legacy"); channel.close(); globalThis.fetch = previous; setWorkerPostTestSink(null); }
});
