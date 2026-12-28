import { blake3 } from "@noble/hashes/blake3.js";
import { unzipSync } from "three/addons/libs/fflate.module.js";
import { IndexedDbDouble } from "../../../../../../../🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";
import { guestBlobStore } from "../../../../🔌️PluginRuntime/🛰️runtime-singletons/guest-blob-effect.ts";
import { expect, test } from "bun:test";
import type { BrowserActorMountedDownloadRequestV1 } from "@semio-tech/framework/browser-bundle/action-handoff";
import { applyDownloadMediaExportEffect } from "../🟦️.ts";

type Download = Parameters<typeof applyDownloadMediaExportEffect>[0];

function download(signed: boolean, retireDuringRead = false): { readonly run: () => Promise<unknown>; readonly reads: string[] } {
  let current = true;
  const reads: string[] = [];
  const args = {
    segmentedDownloadAbortRef: { current: new AbortController() },
    uiLocaleRef: { current: "en" },
    showTransientNoticeRef: { current: () => undefined },
    isCurrentEffectOwner: () => current,
    effect: { downloadMediaExport: { filename: "terrain.asc", mimeType: "text/plain", encoding: "semio-segmented-handle-v1:identity", data: "91" } },
    baseSession: { pluginId: "gis", instanceId: 17 },
    effectOwner: {
      plugin: {
        takeSegmentedDownloadChunk: async (id: number, operation: bigint) => {
          reads.push(`local:${id}:${operation}`);
          return undefined;
        },
      },
      ...(signed ? {
        browserActor: {
          current: () => current,
          refresh: () => {},
          takeSegmentedDownloadChunk: async (operation: bigint) => {
            reads.push(`signed:${operation}`);
            if (retireDuringRead) current = false;
            return reads.length === 1 ? new Uint8Array([36, 37]) : undefined;
          },
        },
      } : {}),
    },
  } as unknown as Download;
  return { run: () => applyDownloadMediaExportEffect(args), reads };
}

test("the shell drains a signed export through the actor that published the effect", async () => {
  const signed = download(true);
  await signed.run();
  expect(signed.reads).toEqual(["signed:91", "signed:91"]);
  const local = download(false);
  await local.run();
  expect(local.reads).toEqual(["local:17:91"]);
});

test("owner retirement during a read aborts the download without falling back", async () => {
  const retired = download(true, true);
  await expect(retired.run()).rejects.toThrow("segmented-download-owner-retired");
  expect(retired.reads).toEqual(["signed:91"]);
});

test("the shell reads and acknowledges claimed geometry before closing the original source", async () => {
  const commands: unknown[] = [];
  const args = {
    segmentedDownloadAbortRef: { current: new AbortController() },
    uiLocaleRef: { current: "en" },
    showTransientNoticeRef: { current: () => undefined },
    isCurrentEffectOwner: () => true,
    effect: { downloadMediaExport: { filename: "geometry.ifc", mimeType: "application/ifc", encoding: "semio-claimed-handle-v1:4:2", data: "91" } },
    baseSession: { pluginId: "bim", instanceId: 0 },
    effectOwner: {
      plugin: null,
      browserActor: {
        mountedDownloadStep: async (request: BrowserActorMountedDownloadRequestV1) => {
          commands.push(request);
          return {
            ...request,
            chunk: request.action === "read" ? { offset: request.offset, bytes: [65, 66], outputClosed: true } : null,
            acknowledged: request.action === "acknowledge",
            sourceClosed: request.action === "close",
          };
        },
      },
    },
  };
  await applyDownloadMediaExportEffect(args as unknown as Download);
  expect(commands).toEqual([
    { operationId: "91", generation: "4", offset: "0", length: 0, action: "read" },
    { operationId: "91", generation: "4", offset: "0", length: 2, action: "acknowledge" },
    { operationId: "91", generation: "4", offset: "2", length: 0, action: "close" },
  ]);
});

test("the shell delivers a retained ZIP through the publishing signed actor without a local query fallback", async () => {
  const blob = Uint8Array.of(103, 108, 84, 70, 2, 0, 0, 0, 24, 0, 0, 0, 4, 0, 0, 0, 74, 83, 79, 78, 123, 125, 32, 32);
  const hash = Buffer.from(blake3(blob)).toString("hex");
  const url = `semio-blob:${hash}:${blob.length}b`;
  const calls: string[] = [];
  let done = 0;
  let delivered: Blob | undefined;
  const originals = { indexedDB: globalThis.indexedDB, document: globalThis.document, window: globalThis.window, create: URL.createObjectURL };
  try {
    globalThis.indexedDB = new IndexedDbDouble().factory;
    await guestBlobStore().pin("test-signed", [{ hash, bytes: blob, mediaType: "application/octet-stream" }]);
    const anchor = { style: {}, click: () => { done += 1; }, remove: () => undefined };
    globalThis.document = { createElement: () => anchor, body: { appendChild: () => undefined } } as never;
    globalThis.window = { setTimeout: () => 0 } as never;
    URL.createObjectURL = (body: Blob) => { delivered = body; return "blob:test-catalog"; };
    await applyDownloadMediaExportEffect({
      segmentedDownloadAbortRef: { current: new AbortController() },
      uiLocaleRef: { current: "en" },
      showTransientNoticeRef: { current: () => undefined },
      isCurrentEffectOwner: () => true,
      effect: { downloadMediaExport: {
        filename: "signed.zip", mimeType: "application/zip", encoding: "retained-zip-v1",
        data: JSON.stringify({ version: 1, revision: "a".repeat(64), entries: [{ path: "catalog.json", text: "{}" }, { path: "meshes/0.glb", reference: url }] }),
      } },
      baseSession: { pluginId: "block", instanceId: 17 },
      effectOwner: {
        plugin: { queryInstance: async () => { throw new Error("signed query fell back to the local actor"); } },
        browserActor: { queryCurrentByteReference: async (request: string) => {
          calls.push(request);
          return JSON.stringify({ version: 1, incarnation: "4", generation: "5", revision: "a".repeat(64), references: request === "identity" ? [] : [request.slice("semio-blob:".length)] });
        } },
      },
    } as unknown as Download);
    expect(calls).toEqual(["identity", url, url, "identity"]);
    expect(done).toBe(1);
    expect(anchor).toHaveProperty("download", "signed.zip");
    const archive = unzipSync(new Uint8Array(await delivered!.arrayBuffer()));
    expect(archive["meshes/0.glb"]).toEqual(blob);
  } finally {
    URL.createObjectURL = originals.create;
    globalThis.indexedDB = originals.indexedDB;
    globalThis.document = originals.document;
    globalThis.window = originals.window;
  }
});
