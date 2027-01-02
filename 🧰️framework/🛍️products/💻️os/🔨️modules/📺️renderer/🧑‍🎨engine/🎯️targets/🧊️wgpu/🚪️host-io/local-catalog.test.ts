import { expect, test, vi } from "vitest";
import { createWgpuPageHostIo } from "./🟦️.ts";

import { decodeBackboneWorkerRequest } from "@semio-tech/framework/backbone";
import { LOCAL_CATALOG_CONFIG_SCHEMA } from "@semio-tech/framework/config/mutations";
import { encodePackValue } from "@semio-tech/framework/packs";
import { encodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import { createWgpuLocalCatalog } from "../🗂️local-catalog/🟦️.ts";
import { localArtifactFolderPathV1 } from "../../../🧱️elements/🏛️ShellHost/🗂️local-catalog/📥️artifact/🟦️.ts";
import { notifyGeneratedFolderPublicationPendingV1 } from "../../../🧱️elements/🏛️ShellHost/🗂️local-catalog/📥️artifact/generated-folder.ts";

const folder = vi.hoisted(() => ({ publishPending: vi.fn(), pendingPublications: async function* () {}, cleanupPrepared: async () => ({ next: null }) }));
vi.mock("../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🗄️indexed-db/🟦️.ts", () => ({ sharedBrowserFolderV1: () => folder }));

test("the worker reads the page catalog after a confirmed admission", async () => {
  let documents: unknown[] = [];
  const catalog = { catalog: () => ({ documents }), admit: async (document: unknown) => { documents = [document]; return true; }, retire: async () => false, dispose: () => {} };
  const io = createWgpuPageHostIo({} as never, undefined, catalog as never);
  const document = { documentId: "weather" };
  expect(await io(JSON.stringify({ op: "local-catalog-admit", document }), null)).toBe("true");
  expect(JSON.parse(await io(JSON.stringify({ op: "local-catalog-read" }), null))).toEqual({ documents: [document] });
});

test("generated catalog publication stays under the page's folder authority", async () => {
  const request = JSON.stringify({ op: "local-catalog-publish-generated", documentId: "preview", generation: "owned", target: "/foreign" });
  const unconfigured = createWgpuPageHostIo({} as never);
  expect(await unconfigured(JSON.stringify({ op: "local-catalog-generated-folder" }), null)).toBe("null");
  expect(await unconfigured(request, null)).toBe("false");
  const publishGenerated = vi.fn(async (_documentId: string, generation: string) => generation === "owned");
  const configured = createWgpuPageHostIo({} as never, undefined, { generatedFolder: () => "/@browser", publishGenerated } as never);
  expect(await configured(JSON.stringify({ op: "local-catalog-generated-folder" }), null)).toBe(JSON.stringify("/@browser"));
  expect(await configured(request, null)).toBe("true");
  expect(publishGenerated).toHaveBeenCalledExactlyOnceWith("preview", "owned");
});

test("the WGPU folder stays pending until the catalog confirms the exact saved WAV", async () => {
  vi.stubGlobal("navigator", { locks: {} });
  vi.stubGlobal("indexedDB", {});
  vi.stubGlobal("addEventListener", vi.fn());
  vi.stubGlobal("removeEventListener", vi.fn());
  const dataDir = "/@browser";
  const documentId = "rendered-preview";
  const path = await localArtifactFolderPathV1(dataDir, documentId);
  const document = { documentId, schema: "stdio.wav", name: "Rendered preview", storage: "folder", target: path,
    surface: { pluginId: "stdio-media", appId: "s.stdio.wav@riff-pcm/*#editor" }, admittedAtMs: 42 };
  const head = { path, documentId, generation: "fresh", publicationState: "pending", pendingPublication: JSON.stringify(document) };
  const requests: ReturnType<typeof decodeBackboneWorkerRequest>[] = [];
  const worker = {
    onmessage: null as ((event: { data: unknown }) => void) | null,
    postMessage: ({ wire }: { wire: Uint8Array }) => requests.push(decodeBackboneWorkerRequest(wire)),
    terminate: vi.fn(),
  };
  let released = false;
  folder.publishPending.mockImplementation(async (requestedPath, requestedId, generation, publish) => {
    if (requestedPath !== path || requestedId !== documentId || generation !== head.generation) return false;
    released = await publish(head);
    return released;
  });
  const catalog = createWgpuLocalCatalog({ dataDir, actor: "catalog-test", workerFactory: () => worker as unknown as Worker, onChange: () => {} });
  try {
    expect(catalog.generatedFolder()).toBe(dataDir);
    expect(await catalog.publishGenerated(documentId, "stale")).toBe(false);
    expect(requests).toHaveLength(1);
    const opened = requests[0];
    if (opened.kind !== "open") throw new Error("Missing the local catalog client");
    const notify = (event: unknown) => worker.onmessage?.({ data: {
      kind: "event", documentId: LOCAL_CATALOG_CONFIG_SCHEMA, clientInstanceId: opened.clientInstanceId, event,
    } });
    const readBack = (documents: readonly unknown[]) => notify({ kind: "documentArchiveReplaced",
      archive: encodeDocumentArchiveBytes({ parent_pack: encodePackValue({ documents }), parent_spr: new Uint8Array(), members: [] }),
    });
    readBack([]);
    const publishing = catalog.publishGenerated(documentId, "fresh");
    await vi.waitFor(() => expect(requests.some(entry => entry.kind === "send" && entry.message.kind === "localMutations")).toBe(true));
    expect(catalog.catalog().documents).toEqual([]);
    readBack([{ ...document, name: "Another revision" }]);
    expect(released).toBe(false);
    notify({ kind: "status", persisted: true, pendingMutations: 0 });
    expect(released).toBe(false);
    readBack([document]);
    expect(await publishing).toBe(true);
    expect(released).toBe(true);
    expect(catalog.catalog().documents).toEqual([document]);
  } finally {
    catalog.dispose();
    vi.unstubAllGlobals();
  }
});


test("alerts the page recovery owner when its event port is available", () => {
  const events = new EventTarget();
  const wake = vi.fn();
  events.addEventListener("semio:generated-folder-publication-pending", wake);
  vi.stubGlobal("dispatchEvent", events.dispatchEvent.bind(events));
  try {
    notifyGeneratedFolderPublicationPendingV1();
    expect(wake).toHaveBeenCalledOnce();
  } finally { vi.unstubAllGlobals(); }
});
