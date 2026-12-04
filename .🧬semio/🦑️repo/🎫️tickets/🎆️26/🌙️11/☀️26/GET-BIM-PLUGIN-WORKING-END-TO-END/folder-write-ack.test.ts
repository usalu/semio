import { afterEach, expect, test } from "bun:test";
import fixture from "./folder-write-ack-fixture.json";
import { encodeDocumentArchiveBytes } from "../../../../../../../🧰️framework/🛍️products/💻️os/🟦️.ts";
import { writeFolder } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📁️folder/✍️write/🟦️.ts";
import { setWorkerPostTestSink } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧾️document-state/🟦️.ts";

const originalFetch = globalThis.fetch;
afterEach(() => { globalThis.fetch = originalFetch; setWorkerPostTestSink(null); });

test("folder acknowledgment waits for the response body before the actor closes", async () => {
  let finish!: () => void;
  const body = new ReadableStream({ start(controller) { finish = () => { controller.enqueue(new TextEncoder().encode(fixture.response)); controller.close(); }; } });
  globalThis.fetch = (async () => new Response(body, { status: fixture.status })) as typeof fetch;
  const events: unknown[] = [];
  setWorkerPostTestSink(event => events.push(event));
  const state = { canonicalFolderMirror: null, folderArchive: null, folderBootstrapped: false, docAbort: new AbortController(), config: { documentId: fixture.documentId, bindings: [] }, openClientInstanceId: "client" };
  const archive = encodeDocumentArchiveBytes({ parent_pack: new Uint8Array([1]), parent_spr: new Uint8Array([2]), members: [] });
  let settled = false;
  const pending = writeFolder(state as never, { kind: "folder", dataClass: "persistedLocalOnly", path: fixture.folder }, archive).then(() => { settled = true; });
  await new Promise(resolve => setTimeout(resolve, 10));
  expect(settled).toBe(false);
  expect(state.folderArchive).toBeNull();
  expect(events).toHaveLength(0);
  finish();
  await pending;
  expect(state.folderArchive).toBe(archive);
  expect(state.folderBootstrapped).toBe(true);
  expect(events).toHaveLength(1);
  state.docAbort.abort();
});

test("an aborted response body cannot acknowledge or retain the archive", async () => {
  let started!: () => void;
  const bodyStarted = new Promise<void>(resolve => { started = resolve; });
  globalThis.fetch = (async () => { started(); return new Response(new ReadableStream({ start() {} }), { status: fixture.status }); }) as typeof fetch;
  const events: unknown[] = [];
  setWorkerPostTestSink(event => events.push(event));
  const state = { canonicalFolderMirror: null, folderArchive: null, folderBootstrapped: false, docAbort: new AbortController(), config: { documentId: fixture.documentId, bindings: [] }, openClientInstanceId: "client" };
  const archive = encodeDocumentArchiveBytes({ parent_pack: new Uint8Array([1]), parent_spr: new Uint8Array([2]), members: [] });
  const pending = writeFolder(state as never, { kind: "folder", dataClass: "persistedLocalOnly", path: fixture.folder }, archive);
  await bodyStarted;
  await Promise.resolve();
  state.docAbort.abort();
  await expect(pending).rejects.toThrow();
  expect(state.folderArchive).toBeNull();
  expect(state.folderBootstrapped).toBe(false);
  expect(events).toHaveLength(0);
});
