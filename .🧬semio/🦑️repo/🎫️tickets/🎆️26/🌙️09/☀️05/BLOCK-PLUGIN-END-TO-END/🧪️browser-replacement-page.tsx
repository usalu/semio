import * as React from "react";
import { createRoot } from "react-dom/client";
import { ShellDocumentLibraryV1, documentLibraryMenuEntriesV1, documentLibraryViewV1, shellBrowserStartupV1, type ShellDocumentHostV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🪝️shell/🟦️.tsx";

const calls: string[] = [];
const app = { id: "s.draw.drawing@1/*#editor", io: { artifactSchema: "s.draw.drawing" } };
let next = 0, current = 0, activeKey = "", failPublish = false, failPrepare = false, cancellation: AbortController | null = null;
const handle = {
  pluginId: "fixture",
  createApp: async () => { calls.push("create"); return ++next; },
  destroyApp: async () => { calls.push("destroy"); },
  loadAppDocumentArchive: async () => { calls.push("load"); },
  readAppDocumentArchive: async () => ({ parent_pack: new TextEncoder().encode("drawing"), parent_spr: new Uint8Array(), members: [] }),
  readAppDocumentIdentity: async () => ({ parent_document_id: "document" }),
};
const host = {
  programs: () => [{ handle, app }],
  primaryApp: () => app,
  instance: () => current,
  activeKey: () => activeKey || null,
  attach: async (_handle: unknown, _app: unknown, instanceId: number, _documentId: string, key: string) => {
    calls.push("attach");
    if (!activeKey) activeKey = key;
    return { runtimeKey: "document", clientInstanceId: `client-${instanceId}` };
  },
  beforeReplace: async () => { calls.push("flush-detach"); if (failPrepare) { calls.push("flush-refused"); throw new Error("flush refused"); } return async () => { calls.push("restore"); }; },
  publish: async (_handle: unknown, _app: unknown, instanceId: number) => {
    calls.push("publish");
    if (failPublish) { cancellation?.abort(); return false; }
    current = instanceId;
    return true;
  },
  close: () => { calls.push("close"); },
  destroy: handle.destroyApp,
  transfer: async (_name: string, signal: AbortSignal, run: (task: { signal: AbortSignal; progress(): void }) => Promise<void>) => {
    cancellation = new AbortController();
    try { await run({ signal: AbortSignal.any([signal, cancellation.signal]), progress() {} }); }
    finally { cancellation = null; }
  },
} as unknown as ShellDocumentHostV1;

Object.assign(window, { harness: {
  start: async () => {
    const opened = await shellBrowserStartupV1(true, handle as never, app as never, [app] as never, "en-US");
    if (!opened) throw new Error("startup refused");
    current = opened.instanceId;
    documentLibraryViewV1.bind(host);
    await new Promise<void>((resolve, reject) => {
      const timeout = setTimeout(() => { stop(); reject(new Error("startup binding timed out")); }, 5000);
      const stop = documentLibraryViewV1.subscribe(() => {
        if (documentLibraryViewV1.snapshot().activeId !== null) { clearTimeout(timeout); stop(); resolve(); }
      });
    });
    createRoot(document.getElementById("root")!).render(<ShellDocumentLibraryV1 locale="en" />);
    calls.length = 0;
  },
  takeover: (fail: boolean, failBefore = false) => { failPublish = fail; failPrepare = failBefore; documentLibraryMenuEntriesV1("en").find(row => row.id === "documents.take-over")!.onSelect(); },
  create: () => documentLibraryMenuEntriesV1("en").find(row => row.id === "documents.create")!.onSelect(),
  calls: () => [...calls],
  activeId: () => documentLibraryViewV1.snapshot().activeId,
} });
