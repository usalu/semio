/** 🧰 Exercises live worker publication with the pinned large archive and an isolated actor. */
import { expect, mock, test } from "bun:test";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import Ajv from "ajv";
import credit from "./🧫️archive-credit.json";
import creditSchema from "./🧫️archive-credit.schema.json";
import { encodeBackboneWorkerRequest, decodeBackboneWorkerRequest, encodeBackboneWorkerResponse } from "@semio-tech/framework/backbone";
import { decodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";

const base = "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/";
const store = new URL(base + "🧾️document-state/🟦️.ts", import.meta.url);
const fixture = await readFile(new URL("./🗑️generated/28/portable-large-0335/large-reconstruction.semio-archive", import.meta.url));
const parent = fixture.subarray(16);
const digest = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const expectedHash = "486ebda7858bb7a674265a231315b55636097b8fdcb7934bda9710fcca2e44ae";
expect(digest(parent)).toBe(expectedHash);
const archive = decodeDocumentArchiveBytes(parent);
type Page = { kind: string; offset: number; total: number; bytes: Uint8Array; requestId: string };
const pages: Page[] = [];
const actor = { suspended: false, readDocumentArchive: async (current: () => boolean) => {
  expect(current()).toBe(true);
  return archive;
} };
const state = { closed: false, openClientInstanceId: credit.clientInstanceId, browserActorReservation: actor };
let posted = (_: Page) => {};
mock.module(fileURLToPath(store), () => ({
  artifactState: () => state,
  post(page: Page) { pages.push(page); posted(page); },
}));
const worker = await import(base + "📤️document-archive/🟦️.ts");
const request = { kind: "document-archive-read", clientInstanceId: credit.clientInstanceId, scope: credit.scope, requestId: credit.requestId } as const;

test("the schema-owned credit is preserved by the real wire codec", () => {
  expect(new Ajv().validate(creditSchema, credit)).toBe(true);
  expect(decodeBackboneWorkerRequest(encodeBackboneWorkerRequest(credit as never))).toEqual(credit);
  expect(() => decodeBackboneWorkerRequest(encodeBackboneWorkerRequest({ ...credit, offset: 0 } as never))).toThrow();
});

test("publishes only one page until its exact owner acknowledges, preserving the pinned hash", async () => {
  pages.length = 0;
  posted = page => {
    if (!page.total) return;
    const ack = { ...request, kind: "document-archive-read-ack", offset: page.offset + page.bytes.length } as const;
    worker.acknowledgeDocumentArchiveReadV1(ack);
  };
  try { await worker.readDocumentArchiveForRendererV1(request); } finally { posted = () => {}; }
  expect(pages).toHaveLength(134);
  const bytes = createHash("sha256"); let offset = 0;
  for (const page of pages) {
    expect(page.kind).toBe("document-archive-page"); expect(page.offset).toBe(offset); expect(page.total).toBe(parent.length);
    expect(page.requestId).toBe(request.requestId); expect(page.bytes.buffer.byteLength).toBe(page.bytes.byteLength);
    expect(page.bytes.byteLength).toBe(Math.min(65536, parent.length - offset)); bytes.update(page.bytes); offset += page.bytes.byteLength;
  }
  expect(offset).toBe(parent.length); expect(bytes.digest("hex")).toBe(expectedHash);
});

test("foreign and wrong-offset credits do not advance; exact cancellation retires the wait", async () => {
  pages.length = 0;
  posted = page => {
    const ack = { ...request, kind: "document-archive-read-ack", offset: page.offset + page.bytes.length } as const;
    worker.acknowledgeDocumentArchiveReadV1({ ...ack, requestId: "other" });
    worker.acknowledgeDocumentArchiveReadV1({ ...ack, clientInstanceId: "other" });
    worker.acknowledgeDocumentArchiveReadV1({ ...ack, scope: { ...ack.scope, spaceId: "other" } });
    worker.acknowledgeDocumentArchiveReadV1({ ...ack, scope: { ...ack.scope, documentId: "other" } });
    worker.acknowledgeDocumentArchiveReadV1({ ...ack, offset: ack.offset + 1 });
    setTimeout(() => worker.cancelDocumentArchiveReadV1({ ...request, kind: "document-archive-read-cancel" }), 20);
  };
  try { await worker.readDocumentArchiveForRendererV1(request); } finally { posted = () => {}; }
  expect(pages.map(page => page.offset)).toEqual([0]);
});

test("a retired worker owner reports failure while waiting for credit", async () => {
  pages.length = 0;
  posted = page => { if (page.total) state.closed = true; };
  try { await worker.readDocumentArchiveForRendererV1(request); } finally { posted = () => {}; state.closed = false; }
  expect(pages.map(page => page.total)).toEqual([parent.length, 0]);
});

test("a native archive failure reports a matching failure sentinel", async () => {
  pages.length = 0;
  const read = actor.readDocumentArchive;
  actor.readDocumentArchive = async () => { throw new Error("native fault"); };
  try { await worker.readDocumentArchiveForRendererV1(request); } finally { actor.readDocumentArchive = read; }
  expect(pages.map(page => page.total)).toEqual([0]);
  expect(pages[0]?.requestId).toBe(request.requestId);
});

test("a stalled credit retires and sends failure", async () => {
  pages.length = 0;
  const original = globalThis.setTimeout;
  globalThis.setTimeout = ((fn: TimerHandler, delay?: number, ...args: unknown[]) => original(fn, delay === 120000 ? 10 : delay, ...args)) as typeof setTimeout;
  try { await worker.readDocumentArchiveForRendererV1(request); } finally { globalThis.setTimeout = original; }
  expect(pages.map(page => page.total)).toEqual([parent.length, 0]);
});

test("the signed renderer and worker exchange real wire pages and credits", async () => {
  const { readSignedDocumentArchiveV1 } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/📦️signed-archive/🟦️.ts");
  class Bridge extends EventTarget {
    postMessage(message: { wire: Uint8Array }) {
      const command = decodeBackboneWorkerRequest(message.wire);
      if (command.kind === "document-archive-read") void worker.readDocumentArchiveForRendererV1(command);
      else if (command.kind === "document-archive-read-ack") worker.acknowledgeDocumentArchiveReadV1(command);
      else if (command.kind === "document-archive-read-cancel") worker.cancelDocumentArchiveReadV1(command);
    }
  }
  pages.length = 0;
  const bridge = new Bridge();
  posted = page => queueMicrotask(() => bridge.dispatchEvent(new MessageEvent("message", { data: { wire: encodeBackboneWorkerResponse(page as never) } })));
  try {
    const result = await readSignedDocumentArchiveV1(bridge as unknown as Worker, credit.scope, credit.clientInstanceId, () => true, new AbortController().signal, () => {});
    expect(digest(result)).toBe(expectedHash); expect(pages).toHaveLength(134);
  } finally { posted = () => {}; }
});
