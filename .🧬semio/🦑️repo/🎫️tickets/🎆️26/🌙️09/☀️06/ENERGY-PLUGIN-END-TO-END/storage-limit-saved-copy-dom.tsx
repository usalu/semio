import { strict as assert } from "node:assert";
import Ajv from "ajv";
import { JSDOM } from "jsdom";
import { visit } from "jsonc-parser";
import React, { act } from "react";
import { createRoot } from "react-dom/client";

const dir = "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧱️storage-limit";
const localizedKeys = new Set<string>();
const localizedSource = await Bun.file(new URL(`${dir}/🔣️.json`, import.meta.url)).text();
visit(localizedSource, {
  onObjectProperty(name, _offset, _length, _line, _column, path) {
    if (path().join(".") !== "texts") return;
    assert(!localizedKeys.has(name), `Duplicate storage-limit text ${name}`);
    localizedKeys.add(name);
  },
});
assert(localizedKeys.has("saveStored"));
const fixture = await Bun.file(new URL(`${dir}/🧪️tests/saved-copy.json`, import.meta.url)).json();
const row = { type: "object", additionalProperties: false, required: ["locale", "label", "partial", "failed"], properties: Object.fromEntries(["locale", "label", "partial", "failed"].map(key => [key, { type: "string", minLength: 1 }])) };
assert(new Ajv().validate({ type: "array", minItems: 2, maxItems: 2, items: row }, fixture));
const dom = new JSDOM("<!doctype html><html><body></body></html>", { url: "https://example.test/" });
for (const name of ["window", "document", "navigator", "HTMLElement", "Event", "DOMException", "MutationObserver"] as const) Object.defineProperty(globalThis, name, { value: dom.window[name], configurable: true });
Object.defineProperty(globalThis, "IS_REACT_ACT_ENVIRONMENT", { value: true, configurable: true });
const { storageLimitV1 } = await import(`${dir}/🟦️.ts`);
const { StorageLimitNoticeV1 } = await import(`${dir}/🟦️.tsx`);
const { storedDocumentFileV1 } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/📚️library/🟦️.ts");
const archive = new Uint8Array([3, 7, 9]);
let reads = 0;
const store = { readBackup: async (id: string) => { assert.equal(id, "saved"); reads++; return { document: { bytes: archive }, entry: { name: "Kept", schema: "drawing" }, references: ["one", "two"] }; } };
const blobs = { get: async (hash: string) => hash === "one" ? { hash, mediaType: "image/png", encoding: "binary", bytes: new Uint8Array([1, 2]) } : undefined };
const file = await storedDocumentFileV1(store as never, blobs as never, "saved", "fallback", 20);
assert.equal(reads, 1); assert.equal(file.name, "Kept"); assert.equal(file.complete, false); assert(file.bytes.length > archive.length);
await assert.rejects(() => storedDocumentFileV1({ readBackup: async () => null } as never, blobs as never, "missing", "fallback"));
assert.equal(storageLimitV1.storable({ pluginId: "saved-copy-test" }, 1, new TextEncoder().encode("edit-0000000000000000#999999"), "doc"), false);
for (const { locale, label, partial, failed } of fixture) {
  const node = document.createElement("div"); document.body.append(node); const root = createRoot(node);
  let settle!: (result: boolean) => void, calls = 0;
  const first = new Promise<boolean>(resolve => { settle = resolve; });
  const save = async () => { calls++; if (calls === 1) return first; if (calls === 2) return false; if (calls === 3) throw new Error("unreadable"); throw new DOMException("cancelled", "AbortError"); };
  await act(async () => { root.render(<StorageLimitNoticeV1 locale={locale} onSaveStored={save}><span>content</span></StorageLimitNoticeV1>); });
  const button = [...node.querySelectorAll("button")].find(button => button.textContent === label)!; assert(button);
  await act(async () => { button.click(); button.click(); });
  assert.equal(calls, 1); assert.equal(button.disabled, true);
  assert.equal((node.querySelector('[data-semio-storage-limit-action="revert"]') as HTMLButtonElement).disabled, true);
  assert.equal(window.dispatchEvent(new Event("beforeunload", { cancelable: true })), false);
  await act(async () => { settle(true); await first; });
  await act(async () => { button.click(); }); assert.equal(node.querySelector('[role="alert"]')?.textContent, partial);
  await act(async () => { button.click(); }); assert.equal(node.querySelector('[role="alert"]')?.textContent, failed);
  await act(async () => { button.click(); }); assert.equal(node.querySelector('[role="alert"]'), null);
  assert.equal(storageLimitV1.snapshot().reached, true);
  assert.equal(window.dispatchEvent(new Event("beforeunload", { cancelable: true })), false);
  await act(async () => root.unmount()); node.remove();
}
const { documentsForShellV1 } = await import(`${dir}/../🪝️shell/🟦️.tsx`);
const shell = documentsForShellV1({});
const handle = { createApp: async () => 17, loadAppDocumentArchive: async () => {}, readAppDocumentArchive: async () => ({ parent_pack: new Uint8Array([3]), parent_spr: new Uint8Array([4]), members: [] }) };
const app = { id: "test", commands: [], io: { artifactSchema: "drawing" } };
await shell.shellBrowserStartupV1(true, handle as never, app as never, [app as never], "en");
shell.documentLibraryViewV1.bind({ activeKey: () => null } as never);
const node = document.createElement("div"); document.body.append(node); const root = createRoot(node);
await act(async () => root.render(<shell.ShellDocumentSaveStateV1 locale="en" />));
assert.equal(node.querySelector('[data-semio-storage-limit-action="save-stored"]'), null);
await act(async () => root.unmount()); node.remove();
console.log(JSON.stringify({ locales: fixture.length, savedStoreReadOnly: true, singleFlight: true, incompleteAndFailure: true, cancellation: true, unloadGuard: true, unstoredShellHasNoSavedCopy: true }));
