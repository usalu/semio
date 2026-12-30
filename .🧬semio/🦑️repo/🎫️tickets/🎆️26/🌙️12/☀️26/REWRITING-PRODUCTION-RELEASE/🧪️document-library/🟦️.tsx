import { createElement, useState } from "react";
import { createRoot } from "react-dom/client";
import { browserArchiveLaneV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🛤️archive-lane/🟦️.ts";
import { documentLibraryMenuEntriesV1, documentLibraryViewV1, ShellDocumentLibraryV1, useBrowserDocumentNameV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🪝️shell/🟦️.tsx";
import { shellBrowserStartupV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🪝️shell/🟦️.tsx";
import { ShellDocumentSwitchCoverV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔀️document-switch/🪟️cover/🟦️.tsx";
import type { AppDefinition } from "@semio-tech/framework";
import type { PluginWasmHandle } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🟦️.tsx";
import type { BrowserDocumentViewPortsV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧭️catalog/🟦️.ts";

const lane = browserArchiveLaneV1();
let editor: Awaited<ReturnType<typeof lane.claim>>;
const ports = {
  programs: () => [],
  activeKey: () => editor === undefined ? null : "river",
  activeWriter: (key: string) => key === "river" && editor !== undefined ? { key, kind: "browser", dataClass: "persistedLocalOnly", epoch: editor.epoch } : null,
} as unknown as BrowserDocumentViewPortsV1;
documentLibraryViewV1.bind(ports);
async function seed(name: string) {
  const grant = await lane.claim("river");
  if (grant === undefined) throw new Error("Cannot seed archive");
  try {
    const saved = await lane.request("river", { method: "PUT", schema: "rewriting", body: Uint8Array.of(1, 1, 7, 0, 0), epoch: grant.epoch, references: [] });
    const identified = await lane.identify("river", grant.epoch, { pluginId: "trinity", appId: "rewriting", documentId: "river", name });
    if (!saved.ok || !identified.ok) throw new Error("Cannot commit seeded archive");
  } finally { await grant.release(); }
}
const boot = { destroyed: 0, finished: false, reopened: false };
const app = { id: "rewriting", io: { artifactSchema: "rewriting" } } as AppDefinition;
const handle = {
  pluginId: "trinity",
  createApp: async () => 1,
  destroyApp: async () => { boot.destroyed++; },
  loadAppDocumentArchive: async (_id: number, _archive: unknown, signal: AbortSignal, progress: (value: { completed: number; total: number }) => void) => {
    progress({ completed: 1, total: 4 });
    await new Promise<void>((_resolve, refuse) => signal.addEventListener("abort", () => refuse(signal.reason), { once: true }));
  },
  readAppDocumentIdentity: async () => ({ parent_document_id: "river" }),
} as unknown as PluginWasmHandle;
Object.assign(window, { seed, boot, keepOpen: async () => { editor = await lane.claim("river"); if (!editor) throw Error("Writer unavailable"); }, closeEditor: async () => { await editor?.release(); editor = undefined; }, resume: async () => {
  boot.reopened = await shellBrowserStartupV1(true, handle, app) !== null;
  boot.finished = true;
} });
function Fixture() {
  const [locale, setLocale] = useState("en");
  const [menu] = documentLibraryMenuEntriesV1(locale);
  const name = useBrowserDocumentNameV1("river");
  return <main>
    <button type="button" onClick={menu.onSelect}>{menu.label}</button>
    <button type="button" onClick={() => setLocale("de-CH")}>Deutsch</button>
    {name === null ? null : <button type="button" onClick={() => documentLibraryViewV1.rename("river")}>Current: {name}</button>}
    <ShellDocumentLibraryV1 locale={locale} />
    <ShellDocumentSwitchCoverV1 locale={locale} />
  </main>;
}
createRoot(document.getElementById("root")!).render(createElement(Fixture));
