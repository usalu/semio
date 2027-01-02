import { join } from "node:path";
import { readFileSync } from "node:fs";
import texts from "./site/texts.json";
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { JSDOM } from "jsdom";
import { prepareBimVolatilePagesStorageV1 } from "./bim-volatile-pages-storage-release-compose.ts";
import fixture from "./bim-volatile-pages-storage.vectors.json";

const candidate = await prepareBimVolatilePagesStorageV1();
const tr = (source: string) => new Bun.Transpiler({ loader: "ts" }).transformSync(source.replace(/^import .*$/gmu, "").replace(/^export /gmu, ""));
function keep(config: Record<string, string>) {
  const values = new Map(Object.entries(config));
  return { get: (key: string) => values.get(key) ?? null, set: (key: string, value: string) => values.set(key, value), remove: (key: string) => values.delete(key) };
}

test("a volatile mount can read appearance preferences without borrowing document storage", () => {
  const box = new JSDOM("", { url: "https://bim.test/" });
  try {
    const source = keep(fixture.device);
    const memory = new Function("createMemoryStoragePort", tr(candidate.memoryText) + "\nreturn { createVolatileShellStorageV1, hasVolatileShellStorageV1 };")(() => keep({}));
    const original = JSON.parse(source.get("semio.os.config")!).preferences;
    const isolated = memory.createVolatileShellStorageV1(source);
    expect(isolated.get("ui.chrome.locale")).toBe("de");
    const result = JSON.parse(isolated.get("semio.os.config")).preferences;
    const db = new Database(":memory:");
    try {
      const expected = db.query("SELECT json_remove(?, '$.\"os.config.local-folders\"') AS config").get(JSON.stringify(original)) as { config: string };
      expect(JSON.parse(expected.config)).toEqual(fixture.expectedPreferences);
    } finally { db.close(); }
    expect(result).toEqual(fixture.expectedPreferences);
    const first = candidate.documentsText.indexOf("export function lastDocumentStoresV1");
    const last = candidate.documentsText.indexOf("/** ✍️ Records", first);
    expect(first).toBeGreaterThan(-1);
    expect(last).toBeGreaterThan(first);
    const stores = new Function("createTabStoragePortV1", "hasVolatileShellStorageV1", tr(candidate.documentsText.slice(first, last).split("/** 📑️")[0]!) + "\nreturn lastDocumentStoresV1;")(
      () => ({ get: (key: string) => box.window.sessionStorage.getItem(key) }), memory.hasVolatileShellStorageV1,
    );
    box.window.sessionStorage.setItem("semio.lastDocument.bim", "kept in tab");
    expect(stores({ ownsPage: true, storage: isolated })).toEqual([isolated]);
    expect(stores({ ownsPage: true, storage: isolated }, true)).toEqual([isolated]);
    expect(candidate.recallText).toContain("lastDocumentStoresV1(input.scope, input.tabOnly)");
    expect(stores({ ownsPage: true, storage: source })).toHaveLength(2);
    expect(isolated.get("semio.lastDocument.bim")).toBeNull();
    source.set("semio.lastDocument.bim", fixture.nextDocument);
    isolated.set("semio.lastDocument.bim", "volatile draft");
    isolated.set("semio.os.config", JSON.stringify({ preferences: { "os.config.theme": "light" } }));
    expect(source.get("semio.lastDocument.bim")).toBe(fixture.nextDocument);
    expect(JSON.parse(source.get("semio.os.config")!).preferences).toEqual(original);
    expect(box.window.sessionStorage.getItem("semio.lastDocument.bim")).toBe("kept in tab");
    expect(candidate.bootText).toContain("createVolatileShellStorageV1(ephemeral ? undefined : createBrowserStoragePort())");
    expect(candidate.shellText).toContain("    const storage = volatileStorage ?? resolveShellScopeStorage(ephemeral, storageNamespace);");
  } finally { box.window.close(); }
});

test("the staged startup leaves browser bookmarks and device settings intact", async () => {
  const box = new JSDOM("<!doctype html><body></body>", { url: "https://bim.test/" });
  try {
    const startupPin = "a6bbb89ca6ee6239d30290086d0192189d57d353718ae017425616d1bf06f6bb";
    const source = readFileSync(join(import.meta.dirname, "🗑️generated", "sheet-objects", startupPin), "utf8");
    expect(Bun.SHA256.hash(source, "hex")).toBe(startupPin);
    expect(readFileSync(join(import.meta.dirname, "site", "page-start.js"), "utf8")).toBe(source);
    const start = new Function(tr(source) + "\nreturn startPage;")();
    const localStorage = box.window.localStorage, sessionStorage = box.window.sessionStorage;
    for (const [key, value] of Object.entries(fixture.device)) localStorage.setItem(key, value);
    sessionStorage.setItem("semio.site.reloaded", "1");
    sessionStorage.setItem("semio.lastDocument.bim", "kept in tab");
    await start({ navigator: { languages: ["en"] }, document: box.window.document,
      console: { error() {} }, setTimeout() {}, clearTimeout() {}, localStorage, sessionStorage,
    }, texts.page, async () => {});
    expect(box.window.document.documentElement.getAttribute("data-semio-store")).toBe("volatile");
    for (const [key, value] of Object.entries(fixture.device)) expect(localStorage.getItem(key)).toBe(value);
    expect(sessionStorage.getItem("semio.lastDocument.bim")).toBe("kept in tab");
  } finally { box.window.close(); }
});

test("the actual React bootstrap hands one isolated port to the mounted Shell", async () => {
  const React = await import("react");
  const { createRoot } = await import("react-dom/client");
  const ts = await import("typescript");
  const box = new JSDOM('<!doctype html><html data-semio-store="volatile"><body><div id="root"></div></body></html>', { url: "https://bim.test/" });
  const globals = { window: box.window, document: box.window.document, navigator: box.window.navigator, IS_REACT_ACT_ENVIRONMENT: true };
  const saved = new Map(Object.keys(globals).map(key => [key, Object.getOwnPropertyDescriptor(globalThis, key)]));
  for (const [key, value] of Object.entries(globals)) Object.defineProperty(globalThis, key, { configurable: true, value });
  let owner: { dispose(): void } | undefined;
  try {
    const source = keep(fixture.device);
    const memory = new Function("createMemoryStoragePort", tr(candidate.memoryText) + "\nreturn { createVolatileShellStorageV1, hasVolatileShellStorageV1 };")(() => keep({}));
    const jsx = (code: string) => ts.transpileModule(code.replace(/^export /gmu, ""), {
      compilerOptions: { jsx: ts.JsxEmit.React, target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.None },
    }).outputText;
    const evaluate = (source: string, name: string, ports: Record<string, unknown>) =>
      new Function(...Object.keys(ports), jsx(source) + "\nreturn " + name + ";")(...Object.values(ports));
    const ui = React.createContext<{ storage: typeof source; initialLocale: string } | null>(null);
    const ShellSiteContext = React.createContext(null);
    const readUiPreferences = () => ({});
    const detectShellLocale = (locale: string) => locale === "de" ? "de" : undefined;
    const nothing = () => {};
    const wrongStorage = () => { throw Error("The volatile shell selected the durable port"); };
    const first = candidate.shellText.indexOf("export function FrameworkOsShell(");
    const last = candidate.shellText.indexOf("function FrameworkOsShellInner(", first);
    expect(first).toBeGreaterThan(-1);
    expect(last).toBeGreaterThan(first);
    const FrameworkOsShell = evaluate(candidate.shellText.slice(first, last), "FrameworkOsShell", {
      React, useState: React.useState, useCallback: React.useCallback, useLayoutEffect: React.useLayoutEffect,
      useEffect: React.useEffect, useRef: React.useRef,
      resolveShellScopeStorage: wrongStorage, isEphemeralShellBrand: () => false,
      readUiPreferences, detectShellLocale, localeRequestToApply: () => undefined,
      disposeShellI18nInstance: nothing, useShellPlatformPrefs: nothing,
      createShellScope: (options: { storage: typeof source; initialLocale: string }) => ({
        ...options, rootRef: { current: null }, portalLayerRef: { current: null }, shellId: "fixture",
      }),
      ShellScopeProvider: ({ scope, children }: { scope: { storage: typeof source; initialLocale: string }; children: import("react").ReactNode }) => React.createElement(ui.Provider, { value: scope }, children),
      FrameworkOsShellInner: () => {
        const scope = React.useContext(ui)!;
        return React.createElement("button", {
          onClick: () => scope.storage.set("semio.lastDocument.bim", "volatile edit"),
          "data-locale": scope.initialLocale,
          "data-mode": memory.hasVolatileShellStorageV1(scope.storage) ? "volatile" : "durable",
        }, "Edit");
      },
    });
    const start = candidate.bootText.indexOf("export async function bootFrameworkOs(");
    const end = candidate.bootText.indexOf("//#endregion Boot", start);
    expect(start).toBeGreaterThan(-1);
    expect(end).toBeGreaterThan(start);
    const boot = evaluate(candidate.bootText.slice(start, end), "bootFrameworkOs", {
      React, createRoot, FrameworkOsShell, ShellSiteContext, shellSiteNavigationItem: nothing,
      resolveFrameworkOsCatalogConfigurationV1: () => ({ catalog: [], boot: { plugins: [] } }),
      installStorageFallbackV1: nothing, resolveShellLocks: () => ({}), mergeShellLockSources: nothing,
      resolveShellDefaults: () => ({}), isEphemeralShellBrand: () => false, clearDurableShellStorage: wrongStorage,
      createMemoryStoragePort: () => keep({}), createBrowserStoragePort: () => source,
      createVolatileShellStorageV1: memory.createVolatileShellStorageV1,
      bootstrapElementsSurfaceChromeDocument: nothing, readUiPreferences, resolveBootAppRole: nothing,
    });
    await React.act(async () => { owner = await boot({ catalog: [] }); });
    const button = box.window.document.querySelector("button");
    expect(button?.getAttribute("data-mode")).toBe("volatile");
    expect(button?.getAttribute("data-locale")).toBe("de");
    source.set("semio.lastDocument.bim", fixture.nextDocument);
    await React.act(async () => { button!.click(); });
    expect(source.get("semio.lastDocument.bim")).toBe(fixture.nextDocument);
    expect(source.get("semio.os.config")).toBe(fixture.device["semio.os.config"]);
  } finally {
    try { await React.act(async () => owner?.dispose()); }
    finally {
      for (const [key, descriptor] of saved) {
        if (descriptor) Object.defineProperty(globalThis, key, descriptor);
        else Reflect.deleteProperty(globalThis, key);
      }
      box.window.close();
    }
  }
});
