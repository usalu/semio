import AjvDraft07 from "ajv";
const authoredReceiptSource={async read(){throw Error("Descriptor oracle did not request a package receipt");}};
import type { PluginCatalogRowsV1 } from "@semio-tech/framework/plugin-catalog";
import { admitPluginCatalogV1, pluginCatalogV1 } from "../../../../🔌️plugin/📇️registry/🟦️.ts";
const emptyCatalogRows: PluginCatalogRowsV1 = { version: 1, targets: [], hosts: [], playgrounds: [] };
import { shouldStartIntroduction } from "@semio-tech/ui/introduction";
import bootLifecycle from "../🧫️fixtures/⏳️boot-lifecycle/🔣️.json";
// @vitest-environment jsdom

import { readModuleTreeSource } from "@semio-tech/framework-compiler-ts/syntax/module-tree";
import reactShellSource from "../../🧱️elements/🐚️Shell/🟦️.tsx?raw";
import ts from "typescript";
import introductionFixture from "../🧫️fixtures/🎓️host-introduction/🔣️.json";
import Ajv from "ajv/dist/2020";
import { createElement } from "react";
import graphlib from "graphlib";
import { createRoot } from "react-dom/client";
import { inject, afterEach, describe, expect, it, vi } from "vitest";
import { PlaygroundBootPlanner, expandPluginRegistry, orderPluginRegistryEntries, createMemoryStoragePort, type PluginCatalog } from "@semio-tech/framework";
import { admitWgpuPluginModules, prepareWgpuPluginModules, assertWgpuPluginPlan, createWgpuOnDemandActivator } from "@semio-tech/framework-renderer-wgpu/plugin-modules";
import descriptorLiveness from "../🧫️fixtures/🧩️plugin-modules/descriptor-liveness.json";
import descriptorLivenessSchema from "../🧫️fixtures/🧩️plugin-modules/descriptor-liveness.schema.json";
import { withDescriptorLivenessV1 } from "../../🧬️schema/🧩️plugin-modules/🫀️liveness.ts";
import pluginModulesFixture from "../🧫️fixtures/🧩️plugin-modules/🔣️.json";
import pluginModulesSchema from "../../🧬️schema/🧩️plugin-modules/🔣️.json";
import fixture from "../🧫️fixtures/🪆️embedded-mount/🔣️.json";
import { bootFrameworkOsWgpu } from "@semio-tech/framework-renderer-wgpu";
import { wgpuRendererBootSourceText as wgpuBootSource } from "@semio-tech/framework-renderer-wgpu/testing/source-text/renderer-boot";
import bootExecutionFixture from "../🧫️fixtures/🎬️boot-execution/🔣️.json";
import serviceStatusFixture from "../🧫️fixtures/⏳️owned-service-status/🔣️.json";
import serviceStatusSchema from "../../🧬️schema/⏳️owned-service-status/🔣️.json";
import { bootFrameworkOs } from "../../🧱️elements/🐚️Shell/🟦️.tsx";
import { initialShellState, shellReducer } from "../../🧱️elements/🐚️Shell/🕹️shell-store/🟦️.ts";
import { createEditorSession, createRasterSession, type WasmBindingsV1 } from "../../🧱️elements/🪪️WasmSessionLoader/🟦️.tsx";
import { parseInstalledServiceStatusV1 } from "@semio-tech/framework-os";
import { parse as parseJsonc } from "jsonc-parser";

vi.mock("@semio-tech/assets", async () => ({ ...await vi.importActual("@semio-tech/assets"), ICON_NAMES: [], ICONS: {} }));

class MountWorker {
  static owners: MountWorker[] = [];
  static stores: MountWorker[] = [];
  static holdClose = false;
  static holdBoot = false;
  static rejectClose = false;
  onmessage: ((event: MessageEvent) => void) | null = null;
  onmessageerror: ((event: MessageEvent) => void) | null = null;
  onerror: ((event: ErrorEvent) => void) | null = null;
  messages: any[] = [];
  terminated = false;
  private readonly events = new EventTarget();
  addEventListener(type: string, listener: EventListenerOrEventListenerObject): void { this.events.addEventListener(type, listener); }
  removeEventListener(type: string, listener: EventListenerOrEventListenerObject): void { this.events.removeEventListener(type, listener); }

  readonly url: string | URL;readonly options: WorkerOptions;
  constructor(url: string | URL, options: WorkerOptions) {
    this.url = url;
    this.options = options;
    (typeof url === "string" ? MountWorker.owners : MountWorker.stores).push(this);
  }

  postMessage(message: any): void {
    this.messages.push(message);
    if (message.kind === "boot") queueMicrotask(() => {
      for (const event of bootLifecycle.progress) this.onmessage?.({ data: { ...event, kind: "boot-progress", lifecycle: message.lifecycle, worker: { degraded: false, recordedOverruns: 0, sustainedOverruns: 0, worstStepMs: 0, worstStepSite: "" } } } as MessageEvent);
      if (!MountWorker.holdBoot) this.acknowledgeBoot();
    });
    if (message.kind === "close" && MountWorker.rejectClose) throw new Error("closed worker channel");
    if (message.kind === "close" && !MountWorker.holdClose) queueMicrotask(() => this.onmessage?.({ data: { kind: "closed", lifecycle: message.lifecycle } } as MessageEvent));
    if (message.kind === "introspect") queueMicrotask(() => this.onmessage?.({ data: { ...message, kind: "introspection", json: JSON.stringify({ windows: [], owner: this.messages.find(message => message.kind === "boot")?.descriptor.pluginVariant }) } } as MessageEvent));
  }

  acknowledgeBoot(): void {
    const message = this.messages.find(message => message.kind === "boot");
    this.onmessage?.({ data: { kind: "booted", lifecycle: message.lifecycle } } as MessageEvent);
  }

  acknowledgeClose(): void {
    const message = this.messages.find(message => message.kind === "close");
    this.onmessage?.({ data: { kind: "closed", lifecycle: message.lifecycle } } as MessageEvent);
  }

  terminate(): void {
    this.terminated = true;
  }
}

const cleanups: (() => void | Promise<void>)[] = [];
const reactHostSource = readModuleTreeSource(`${import.meta.dirname}/../../🧱️elements/🏛️ShellHost/🎮️focus-and-input/🟦️.tsx`);

describe("boot execution capabilities", () => {
  it("waits for the owner status while retaining operation identity", () => {
    const validate = new AjvDraft07({ strict: true }).compile(serviceStatusSchema);
    expect(validate(serviceStatusFixture), JSON.stringify(validate.errors)).toBe(true);
    expect(validate({ ...serviceStatusFixture, phase: "idle" })).toBe(false);
    const row = serviceStatusFixture;
    const initial = initialShellState({ locale: "en", plugins: [], storage: createMemoryStoragePort() });
    const opened = shellReducer(initial, { type: "OPEN_INFERENCE_PORT", runtimeKey: row.runtimeKey, operationEpoch: row.operationEpoch });
    expect(opened.inference).toEqual({ portByRuntimeKey: {}, operationEpoch: row.operationEpoch, operationRuntimeKey: row.runtimeKey });
    const status = parseInstalledServiceStatusV1(row.status);
    expect(status).toEqual(row.status);
    expect(status).toEqual(parseJsonc(JSON.stringify(row.status)));
    const foreign = shellReducer(opened, { type: "SET_INFERENCE_PORT_FOR_DOCUMENT", runtimeKey: "other/service", status });
    expect(foreign.inference).toBe(opened.inference);
    const received = shellReducer(opened, { type: "SET_INFERENCE_PORT_FOR_DOCUMENT", runtimeKey: row.runtimeKey, status });
    expect(received.inference).toEqual({ portByRuntimeKey: { [row.runtimeKey]: row.status }, operationEpoch: row.operationEpoch, operationRuntimeKey: row.runtimeKey });
    const cleared = shellReducer(received, { type: "CLEAR_INFERENCE_PORT_FOR_DOCUMENT", runtimeKey: row.runtimeKey });
    expect(cleared.inference).toEqual(initial.inference);
  });

  it("keeps operational capabilities in their declared execution carrier", () => {
    for (const row of bootExecutionFixture.carriers) {
      const source = row.id === "react" ? reactShellSource : wgpuBootSource;
      const tree = ts.createSourceFile("boot.tsx", source, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
      const name = row.id === "react" ? "FrameworkOsBootExecution" : "FrameworkOsWgpuBootExecution";
      const carrier = tree.statements.find(statement => ts.isTypeAliasDeclaration(statement) && statement.name.text === name);
      expect(carrier, name).toBeDefined();
      if (!carrier || !ts.isTypeAliasDeclaration(carrier) || !ts.isTypeLiteralNode(carrier.type)) throw new Error("execution carrier is explicit");
      const fields = carrier.type.members.map(member => member.name?.getText(tree));
      expect(fields).toEqual(row.fields);
      const axesName = row.id === "react" ? "FrameworkOsBootOptions" : "FrameworkOsWgpuBootOptions";
      const axes = tree.statements.find(statement => ts.isTypeAliasDeclaration(statement) && statement.name.text === axesName);
      if (!axes || !ts.isTypeAliasDeclaration(axes) || !ts.isTypeLiteralNode(axes.type)) throw new Error("boot axes are explicit");
      expect(axes.type.members.map(member => member.name?.getText(tree)).filter(name => row.fields.includes(name!))).toEqual([]);
    }
  });

  it("forwards lifecycle controls and admits only the explicitly requested locale", async () => {
    installBrowserRuntime();
    for (const [index, row] of bootExecutionFixture.locales.entries()) {
      vi.spyOn(navigator, "language", "get").mockReturnValue(row.requested);
      let reference: string | null = null;
      try { const language = new Intl.Locale(row.requested).language; reference = ["en", "de"].includes(language) ? language : null; } catch { }
      expect(reference).toBe(row.expected);
      const root = document.createElement("main");
      root.id = "boot-execution-" + index;
      document.body.append(root);
      const before = MountWorker.owners.length;
      const events: string[] = [];
      const abort = new AbortController();
      const pending = bootFrameworkOsWgpu({ extensionStoreConfigured: false, catalog: emptyCatalogRows, rootId: root.id }, { rendererWasmUrl: "https://example.test/custom.wasm", frameWorkerUrl: "https://example.test/frame.js", suppressAutoIntroduction: true, signal: abort.signal, onProgress: event => events.push(event.stage) });
      if (row.expected === null) {
        await expect(pending).rejects.toThrow("locale");
        expect(MountWorker.owners).toHaveLength(before);
        expect(root.childElementCount).toBe(0);
      } else {
        const dispose = await pending;
        cleanups.push(dispose);
        const worker = MountWorker.owners.at(-1)!;
        const boot = worker.messages.find(message => message.kind === "boot");
        expect(root.lang).toBe(reference);
        expect(boot.locale).toBe(reference);
        expect(worker.url).toContain("https://example.test/frame.js");
        expect(boot.bindingsWasmUrl).toBe("https://example.test/custom.wasm");
        expect(boot.introductionSuppressed).toBe(true);
        expect(events).toEqual(bootLifecycle.progress.map(event => event.stage));
        await dispose();
      }
    }
  });
});

afterEach(async () => {
  for (const cleanup of cleanups.splice(0)) await cleanup();
  document.body.replaceChildren();
  MountWorker.owners = [];
  MountWorker.stores = [];
  MountWorker.holdClose = false;
  MountWorker.holdBoot = false;
  MountWorker.rejectClose = false;
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

/** 👁️ Settles when every root holds a rendered shell: it waits on the roots' own mutations (no polling clock), so a loaded machine only delays the mount, and the test timeout stays the one budget. */
function untilShellsReady(roots: readonly HTMLElement[]): Promise<void> {
  return new Promise(resolve => {
    const ready = () => roots.every(root => root.querySelector("[data-shell-ready]") !== null);
    const observer = new MutationObserver(() => {
      if (!ready()) return;
      observer.disconnect();
      resolve();
    });
    for (const root of roots) observer.observe(root, { childList: true, subtree: true, attributes: true });
    if (ready()) {
      observer.disconnect();
      resolve();
    }
  });
}

function mountRoots() {
  return fixture.roots.map(row => {
    const root = document.createElement("main");
    root.id = row.id;
    Object.defineProperties(root, { clientWidth: { value: row.width }, clientHeight: { value: row.height } });
    document.body.append(root);
    return root;
  });
}

function installBrowserRuntime() {
  vi.stubGlobal("Worker", MountWorker);
  vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
  vi.stubGlobal("Image", class { onload?: () => void; set src(_value: string) { queueMicrotask(() => this.onload?.()); } });
  vi.stubGlobal("ImageData", class { data: Uint8ClampedArray; readonly width: number;readonly height: number;constructor(width: number, height: number) {this.width=width;this.height=height; this.data = new Uint8ClampedArray(width * height * 4); } });
  Object.defineProperty(HTMLCanvasElement.prototype, "transferControlToOffscreen", { configurable: true, value: () => ({}) });
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue({ clearRect() {}, drawImage() {}, getImageData: () => ({ width: 24, height: 24, data: new Uint8ClampedArray(24 * 24 * 4) }) } as any);
}

describe("embedded WGPU mount lifecycle", () => {

  it("opts a mounted WGPU shell into only its host-issued same-origin Hub scope", async () => {
    installBrowserRuntime();
    const root = document.createElement("main");
    root.id = "scoped-hub-smoke";
    document.body.append(root);
    const serviceWorker = Object.getOwnPropertyDescriptor(navigator, "serviceWorker");
    const locks = Object.getOwnPropertyDescriptor(navigator, "locks");
    Object.defineProperty(navigator, "serviceWorker", { configurable: true, value: {} });
    Object.defineProperty(navigator, "locks", { configurable: true, value: {} });
    vi.stubGlobal("caches", {});
    const hash = "a".repeat(64);
    const entry = (pluginId: string) => ({ pluginId, packageId: "semio:" + pluginId, version: "0.1.0", bundleSha256: hash, componentSha256: hash, descriptorByteSha256: hash, receiptSha256: hash, dependencies: [], tags: [], dialectArtifactKinds: [], extendsPluginId: null, bundleByteLength: 100, entry: "index.js" });
    const fetchIndex = vi.spyOn(globalThis, "fetch").mockImplementation(async () => Response.json({ schema: "semio.os.plugin-module-index/v1", generationId: hash, modules: [entry("outside"), entry("video")] }));
    try {
      const dispose = await bootFrameworkOsWgpu({ extensionStoreConfigured: false, catalog: emptyCatalogRows, rootId: root.id, hub: { hubUrl: location.origin, user: "", dataDir: "" }, hubPluginDiscovery: { pluginIds: ["video"] }, locks: { locale: "en" } });
      cleanups.push(dispose);
      const boot = MountWorker.owners.at(-1)!.messages.find(message => message.kind === "boot");
      expect(boot.hubPluginDiscoveryAvailable).toBe(true);
      const result = await dispose.discoverHubPlugins(new AbortController().signal);
      expect(result.plugins.map(plugin => plugin.pluginId)).toEqual(["video"]);
      expect(fetchIndex).toHaveBeenCalledWith("/_semio/hub/trusted-catalog/plugin-modules", expect.anything());
      const owner = MountWorker.owners.at(-1)!;
      await dispose.replaceHubPluginDiscoveryScope(null, new AbortController().signal);
      expect(owner.messages.at(-1)).toEqual({ kind: "host-hub-plugin-scope-changed", lifecycle: boot.lifecycle, enabled: false });
      await expect(dispose.discoverHubPlugins(new AbortController().signal)).rejects.toThrow();
      await dispose.replaceHubPluginDiscoveryScope({ pluginIds: ["outside"] }, new AbortController().signal);
      expect(owner.messages.at(-1)).toEqual({ kind: "host-hub-plugin-scope-changed", lifecycle: boot.lifecycle, enabled: true });
      expect((await dispose.discoverHubPlugins(new AbortController().signal)).plugins.map(plugin => plugin.pluginId)).toEqual(["outside"]);
      await dispose();
      await expect(dispose.discoverHubPlugins(new AbortController().signal)).rejects.toThrow();
    } finally {
      if (serviceWorker) Object.defineProperty(navigator, "serviceWorker", serviceWorker); else delete (navigator as any).serviceWorker;
      if (locks) Object.defineProperty(navigator, "locks", locks); else delete (navigator as any).locks;
    }
  });


  it("keeps independent DOM roots and retirement equal to React's root oracle", async () => {
    const roots = mountRoots();
    const oracle = roots.map((root, index) => {
      const owner = createRoot(root);
      owner.render(createElement("canvas", { "data-owner": fixture.roots[index]!.id }));
      return owner;
    });
    await vi.waitFor(() => expect(document.querySelectorAll("canvas")).toHaveLength(fixture.expected.canvases));
    oracle[0]!.unmount();
    expect(roots[0]!.childElementCount).toBe(0);
    expect(roots[1]!.querySelector("canvas")?.dataset.owner).toBe(fixture.expected.remainingRoot);
    oracle[1]!.unmount();
  });

  it("boots through isolated frame Workers and disposes only its own owner", async () => {
    installBrowserRuntime();
    const roots = mountRoots();
    const disposers: (() => Promise<void>)[] = [];
    for (const row of fixture.roots) {
      const dispose = await bootFrameworkOsWgpu({ extensionStoreConfigured: false, catalog: emptyCatalogRows, rootId: row.id, plugin: row.variant, locks: { locale: row.locale },
        rendererModuleUrl: "data:text/javascript,export default async function(){};export function semioWgpuWorkerBootstrap(){}",
      });
      disposers.push(dispose);
      cleanups.push(dispose);
    }
    expect(MountWorker.owners).toHaveLength(fixture.expected.workers);
    expect(MountWorker.stores, "each mount opens its own local catalog store Worker beside its frame Worker").toHaveLength(fixture.expected.workers);
    expect(document.querySelectorAll("canvas")).toHaveLength(fixture.expected.canvases);
    expect(new Set([...document.querySelectorAll("[id]")].map(node => node.id)).size).toBe(document.querySelectorAll("[id]").length);
    for (const [index, owner] of MountWorker.owners.entries()) expect(owner.messages.find(message => message.kind === "boot").descriptor.pluginVariant).toBe(fixture.roots[index]!.variant);
    await disposers[0]!();
    expect(MountWorker.owners.map(owner => owner.terminated)).toEqual(fixture.expected.workerStoppedAfterFirstDispose);
    expect(MountWorker.stores.map(store => store.terminated), "the local catalog store Worker retires with its own owner only").toEqual(fixture.expected.workerStoppedAfterFirstDispose);
    expect(roots[0]!.childElementCount).toBe(0);
    expect(roots[1]!.querySelector("canvas")).not.toBeNull();
    await disposers[0]!();
    expect(MountWorker.owners[1]!.terminated).toBe(false);
    await disposers[1]!();
    expect(MountWorker.owners.every(owner => owner.terminated)).toBe(fixture.expected.allStoppedAfterFinalDispose);
    expect(MountWorker.stores.every(store => store.terminated)).toBe(fixture.expected.allStoppedAfterFinalDispose);
    expect(document.querySelectorAll("canvas")).toHaveLength(0);
  });

  it("retires descendant shards and refuses late shard creation after its owner closes", async () => {
    installBrowserRuntime();
    mountRoots();
    const dispose = await bootFrameworkOsWgpu({ extensionStoreConfigured: false, catalog: emptyCatalogRows, rootId: fixture.roots[0]!.id });
    cleanups.push(dispose);
    const frame = MountWorker.owners[0]!;
    frame.onmessage?.({ data: { kind: "shard-spawn", shardIndex: 0, url: "https://example.test/shard.js" } } as MessageEvent);
    const shard = MountWorker.owners[1]!;
    await dispose();
    const stopped = shard.terminated;
    frame.onmessage?.({ data: { kind: "shard-spawn", shardIndex: 1, url: "https://example.test/shard.js" } } as MessageEvent);
    const lateIgnored = MountWorker.owners.length === 2;
    expect(stopped).toBe(fixture.expected.descendantWorkerRetired);
    expect(lateIgnored).toBe(fixture.expected.lateWorkerSpawnIgnored);
  });

  it("exposes accepted introspection through its own mount and refuses retired owners", async () => {
    installBrowserRuntime();
    mountRoots();
    const first = await bootFrameworkOsWgpu({ extensionStoreConfigured: false, catalog: emptyCatalogRows, rootId: fixture.roots[0]!.id, plugin: fixture.roots[0]!.variant });
    const second = await bootFrameworkOsWgpu({ extensionStoreConfigured: false, catalog: emptyCatalogRows, rootId: fixture.roots[1]!.id, plugin: fixture.roots[1]!.variant });
    cleanups.push(first, second);
    expect(JSON.parse(await first.introspection.dumpChrome()).owner).toBe(fixture.roots[0]!.variant);
    expect(JSON.parse(await second.introspection.dumpChrome()).owner).toBe(fixture.roots[1]!.variant);
    await first();
    await expect(first.introspection.dumpChrome()).rejects.toThrow("wgpu-mount-retired");
    expect(JSON.parse(await second.introspection.dumpChrome()).owner).toBe(fixture.roots[1]!.variant);
  });

  it("makes every disposal caller wait for the same Worker retirement", async () => {
    installBrowserRuntime();
    mountRoots();
    const dispose = await bootFrameworkOsWgpu({ extensionStoreConfigured: false, catalog: emptyCatalogRows, rootId: fixture.roots[0]!.id });
    cleanups.push(dispose);
    MountWorker.holdClose = true;
    let firstDone = false;
    let secondDone = false;
    const first = dispose().then(() => { firstDone = true; });
    const second = dispose().then(() => { secondDone = true; });
    await Promise.resolve();
    await Promise.resolve();
    const waited = !firstDone && !secondDone;
    MountWorker.owners[0]!.acknowledgeClose();
    await Promise.all([first, second]);
    expect(waited).toBe(fixture.expected.retirementWaitsForWorker);
    expect(MountWorker.owners[0]!.terminated).toBe(true);
  });

  it("retires the previous root owner before installing its replacement", async () => {
    installBrowserRuntime();
    const roots = mountRoots();
    const first = await bootFrameworkOsWgpu({ extensionStoreConfigured: false, catalog: emptyCatalogRows, rootId: fixture.roots[0]!.id });
    cleanups.push(first);
    const second = await bootFrameworkOsWgpu({ extensionStoreConfigured: false, catalog: emptyCatalogRows, rootId: fixture.roots[0]!.id, plugin: fixture.roots[1]!.variant });
    cleanups.push(second);
    expect(MountWorker.owners[0]!.terminated).toBe(fixture.expected.replacementRetiresPrevious);
    expect(MountWorker.owners[1]!.terminated).toBe(false);
    await first();
    expect(roots[0]!.querySelector("canvas")).not.toBeNull();
    expect(MountWorker.owners[1]!.terminated).toBe(false);
  });

  it.each(["error", "unreachable-close"] as const)("settles retirement when the Worker is %s", async failure => {
    installBrowserRuntime();
    mountRoots();
    const dispose = await bootFrameworkOsWgpu({ extensionStoreConfigured: false, catalog: emptyCatalogRows, rootId: fixture.roots[0]!.id });
    cleanups.push(dispose);
    const owner = MountWorker.owners[0]!;
    if (failure === "error") {
      MountWorker.holdClose = true;
      vi.spyOn(console, "error").mockImplementation(() => {});
      owner.onerror?.({ message: "Worker stopped" } as ErrorEvent);
    } else MountWorker.rejectClose = true;
    const retirement = dispose();
    await Promise.resolve();
    const stopped = owner.terminated;
    if (!stopped) owner.acknowledgeClose();
    await retirement;
    expect(stopped).toBe(fixture.expected.crashedWorkerRetires);
  });

});


describe("embedded WGPU introduction policy", () => {
  it("matches the owned neutral policy and independent host suppression oracle", () => {
    for (const row of introductionFixture.cases) {
      const input = { appId: row.appId, hasIntroduction: row.hasIntroduction, tutorialActive: row.tutorialActive, suppressed: row.iframe || row.suppressed, replayOnLoad: row.replayOnLoad, seenOnDevice: row.seenOnDevice, dismissedInSession: false };
      expect(input.suppressed, row.id).toBe(row.expectedSuppressed);
      expect(shouldStartIntroduction(input), row.id).toBe(row.expectedAutoStart);
    }
  });


  it("matches the neutral first-frame policy against the authored React predicate", () => {
    const tree = ts.createSourceFile("focus-and-input.tsx", reactHostSource, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
    let call: ts.CallExpression | undefined;
    const visit = (node: ts.Node) => { if (ts.isCallExpression(node) && node.expression.getText(tree) === "shouldStartIntroduction") call = node; ts.forEachChild(node, visit); };
    visit(tree);
    expect(call).toBeDefined();
    const compiled = ts.transpileModule("const input = " + call!.arguments[0]!.getText(tree) + "; return shouldStartIntroduction(input);", { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText;
    const oracle = new Function("shouldStartIntroduction", "session", "activeIntroduction", "shellState", "suppressAutoIntroduction", "replayIntroductionOnLoad", "readStoredIntroductionSeen", "scope", "introductionSeenKey", "dismissedIntroductionAppIdsRef", compiled);
    for (const row of introductionFixture.cases) expect(oracle(shouldStartIntroduction, { app: { id: row.appId } }, row.hasIntroduction ? {} : null, { tutorial: { activeTutorialId: row.tutorialActive ? "tutorial" : null } }, row.iframe || row.suppressed, row.replayOnLoad, () => row.seenOnDevice, { storage: {} }, row.appId, { current: new Set() }), row.id).toBe(row.expectedAutoStart);
  });
it("carries initial and live suppression to only its owning frame Worker", async () => {
    installBrowserRuntime();
    mountRoots();
    const first = await bootFrameworkOsWgpu({ extensionStoreConfigured: false, catalog: emptyCatalogRows, rootId: fixture.roots[0]!.id }, { suppressAutoIntroduction: true });
    const second = await bootFrameworkOsWgpu({ extensionStoreConfigured: false, catalog: emptyCatalogRows, rootId: fixture.roots[1]!.id }, { suppressAutoIntroduction: false });
    cleanups.push(first, second);
    expect(MountWorker.owners.map(owner => owner.messages.find(message => message.kind === "boot").introductionSuppressed)).toEqual([true, false]);
    (first as any).setIntroductionSuppressed(false);
    expect(MountWorker.owners[0]!.messages.find(message => message.kind === "host-introduction-policy").suppressed).toBe(false);
    expect(MountWorker.owners[1]!.messages.some(message => message.kind === "host-introduction-policy")).toBe(false);
  });
});


describe("explicit embedded plugin registry", () => {
  it("validates neutral bounded module inputs through the independent schema oracle", () => {
    const validate = new Ajv({ strict: true }).addKeyword("x-semio-admission").compile(pluginModulesSchema);
    expect(validate(pluginModulesFixture.valid), JSON.stringify(validate.errors)).toBe(true);
    for (const invalid of pluginModulesFixture.invalid) expect(validate(invalid)).toBe(false);
    expect(validate(Array.from({ length: 257 }, () => pluginModulesFixture.valid[0]))).toBe(false);
  });

  it("carries explicit module URLs to its owned Worker without catalogue substitution", async () => {
    installBrowserRuntime();
    mountRoots();
    const plugins = pluginModulesFixture.valid;
    const dispose = await bootFrameworkOsWgpu({ extensionStoreConfigured: false, catalog: emptyCatalogRows, rootId: fixture.roots[0]!.id, plugin: "custom.host", plugins });
    cleanups.push(dispose);
    const boot = MountWorker.owners[0]!.messages.find(message => message.kind === "boot");
    expect(boot.plugins).toEqual(plugins.map(row => ({ ...row, moduleUrl: new URL(row.moduleUrl, window.location.href).href })));
  });
});


const emptyPluginCatalog: PluginCatalog = { plugins: [], extensions: [], hosts: [], playgrounds: [], moduleUrl: () => { throw new Error("outside supplied registry"); }, extensionModuleUrl: () => { throw new Error("outside supplied registry"); } };

function describedModule(id: string, dependencies: readonly { readonly pluginId: string; readonly version?: string }[] = [], version = "1.0.0") {
  return { packageId: id, componentSha256: "a".repeat(64), manifest: { pluginId: id, label: id, version, apps: [], workflows: [], examples: [], dependencies } };
}

describe("explicit embedded plugin registry admission", () => {
  it("agrees with Ajv and the independent DOM URL parser on bounded input vectors", () => {
    const validate = new Ajv({ strict: true }).addKeyword("x-semio-admission").compile(pluginModulesSchema);
    const admitted = admitWgpuPluginModules(pluginModulesFixture.valid, pluginModulesFixture.baseUrl);
    expect(validate(admitted)).toBe(true);
    for (let index = 0; index < admitted.length; index++) {
      const document = window.document.implementation.createHTMLDocument();
      const base = document.createElement("base");
      base.href = pluginModulesFixture.baseUrl;
      document.head.append(base);
      const anchor = document.createElement("a");
      anchor.href = pluginModulesFixture.valid[index]!.moduleUrl;
      expect(admitted[index]!.moduleUrl).toBe(anchor.href);
    }
    for (const rows of [...pluginModulesFixture.invalid, ...pluginModulesFixture.semanticInvalid]) expect(() => admitWgpuPluginModules(rows, pluginModulesFixture.baseUrl)).toThrow();
    expect(admitWgpuPluginModules([], pluginModulesFixture.baseUrl)).toEqual([]);
    expect(() => admitWgpuPluginModules(Array.from({ length: 257 }, (_, index) => ({ pluginId: `plugin${index}`, moduleUrl: `https://example.test/${index}.js` })), pluginModulesFixture.baseUrl)).toThrow();
    const bytes = Array.from({ length: 32 }, (_, index) => ({ pluginId: `plugin${index}`, moduleUrl: `https://example.test/${index}/${"a".repeat(4060)}.js` }));
    expect(() => admitWgpuPluginModules(bytes, pluginModulesFixture.baseUrl)).toThrow("module bytes");
  });

  it("selects only supplied custom modules with the React registry and graphlib dependency oracles", async () => {
    for (const row of pluginModulesFixture.selection) {
      const rows: readonly { readonly pluginId: string; readonly dependencies?: readonly { readonly pluginId: string; readonly version?: string }[] }[] = row.rows;
      const modules = admitWgpuPluginModules(row.rows.map(({ pluginId, moduleUrl }) => ({ pluginId, moduleUrl })), pluginModulesFixture.baseUrl);
      const prepared = await prepareWgpuPluginModules(emptyPluginCatalog, modules, authoredReceiptSource, { readDescriptor: async id => describedModule(id, rows.find(module => module.pluginId === id)?.dependencies ?? []) });
      const planner = new PlaygroundBootPlanner(prepared.catalog, row.variant, undefined, "selection" in row ? row.selection as "all" : "variant");
      while (planner.step()) {}
      const plan = planner.finish();
      const react = expandPluginRegistry(row.rows, "selection" in row && row.selection === "all" ? undefined : row.variant);
      const graph = new graphlib.Graph({ directed: true });
      for (const module of react) graph.setNode(module.pluginId);
      for (const module of react) for (const edge of module.dependencies ?? []) graph.setEdge(edge.pluginId, module.pluginId);
      const missing = react.some(module => (module.dependencies ?? []).some(edge => !react.some(other => other.pluginId === edge.pluginId)));
      const oracleRefused = react.length === 0 || missing || !graphlib.alg.isAcyclic(graph);
      expect(oracleRefused).toBe("refused" in row && row.refused);
      if (oracleRefused) expect(() => assertWgpuPluginPlan(plan, prepared, "variant")).toThrow();
      else {
        assertWgpuPluginPlan(plan, prepared, "variant");
        expect(plan.plugins.map(module => module.pluginId)).toEqual(row.expected);
        expect(graphlib.alg.topsort(graph)).toEqual(row.expected);
        expect(orderPluginRegistryEntries(react).order.map(module => module.pluginId)).toEqual(row.expected);
      }
    }
  });

  it("defers pre-read modules until demand and starts required edges first", async () => {
    for (const scenario of pluginModulesFixture.deferredBoot) {
      const modules = [{ pluginId: "gis", moduleUrl: "https://example.test/gis.js" }, { pluginId: "stdio", moduleUrl: "https://example.test/stdio.js" }];
      const catalog: PluginCatalog = { ...emptyPluginCatalog, plugins: [
        { pluginId: "gis", wasmOut: modules[0]!.moduleUrl, role: "plugin", contributes: [], consumes: [], dependsOn: ["stdio"] },
        { pluginId: "stdio", wasmOut: modules[1]!.moduleUrl, role: "plugin", contributes: [], consumes: [], dependsOn: [], activationEvents: ["on-artifact:markdown"] },
      ] };
      const descriptor = async (id: string) => describedModule(id, id === "gis" ? [{ pluginId: "stdio", version: "=1.0.0", ...(scenario.activation === "on-demand" ? { activation: "on-demand" as const } : {}) }] : []);
      const prepared = await prepareWgpuPluginModules(catalog, modules, authoredReceiptSource, { ...(scenario.selection === "all" ? {} : { bootVariant: "gis" }), readDescriptor: descriptor });
      const plan = new PlaygroundBootPlanner(prepared.catalog, "gis", undefined, scenario.selection === "all" ? "all" : "variant").finish();
      assertWgpuPluginPlan(plan, prepared, scenario.selection === "all" ? "all" : "variant");
      expect(plan.plugins.map(row => row.pluginId)).toEqual(scenario.boot);
      const graph = new graphlib.Graph({ directed: true });
      for (const id of scenario.boot) graph.setNode(id);
      if (scenario.activation === "required") graph.setEdge("stdio", "gis");
      expect(graphlib.alg.topsort(graph)).toEqual(scenario.boot);
      const mounted: string[] = [];
      const activator = createWgpuOnDemandActivator(prepared, authoredReceiptSource, { mounted: plan.plugins, readDescriptor: descriptor, mount: async id => { mounted.push(id); } });
      const first = await activator.request({ kind: "event", event: "on-artifact:markdown" });
      await activator.request({ kind: "event", event: "on-artifact:markdown" });
      expect(first.active).toEqual(scenario.demand);
      expect(mounted).toEqual(scenario.demand);
    }
  });

  it("refuses foreign descriptors and exact dependency version mismatches before actors", async () => {
    const modules = admitWgpuPluginModules(pluginModulesFixture.valid, pluginModulesFixture.baseUrl);
    const ajv = new Ajv({ strict: true }).addKeyword("x-semio-admission");
    ajv.addSchema(pluginModulesSchema);
    const validateAuthority = ajv.compile({ $ref: `${pluginModulesSchema.$id}#/$defs/descriptorAuthority` });
    for (const row of pluginModulesFixture.authority) {
      const descriptor = describedModule(row.received, row.dependencies);
      const structural = validateAuthority(descriptor.manifest);
      const duplicate = new Set(row.dependencies.map(edge => edge.pluginId)).size !== row.dependencies.length;
      expect(!structural || duplicate || row.received !== row.requested).toBe(row.refused);
      const admission = prepareWgpuPluginModules(emptyPluginCatalog, [{ pluginId: row.requested, moduleUrl: modules[0]!.moduleUrl }], authoredReceiptSource, { readDescriptor: async () => descriptor });
      if (row.refused) await expect(admission).rejects.toThrow();
      else expect((await admission).packages.get(row.requested)?.manifest.pluginId).toBe(row.requested);
    }
    const prepared = await prepareWgpuPluginModules(emptyPluginCatalog, modules, authoredReceiptSource, { readDescriptor: async id => describedModule(id, id === "custom.host" ? [{ pluginId: "custom.core", version: "=2.0.0" }] : []) });
    expect(() => assertWgpuPluginPlan(new PlaygroundBootPlanner(prepared.catalog, "custom.host").finish(), prepared, "variant")).toThrow("descriptor dependency graph");
    await expect(prepareWgpuPluginModules(emptyPluginCatalog, modules, authoredReceiptSource, { readDescriptor: async id => describedModule(id, [{ pluginId: "custom.core", version: "^1" }]) })).rejects.toThrow("dependency version");
    await expect(prepareWgpuPluginModules(emptyPluginCatalog, modules, authoredReceiptSource, { readDescriptor: async id => describedModule(id, [{ pluginId: "custom.core" }, { pluginId: "custom.core" }]) })).rejects.toThrow("dependency identity");
  });

  it("withdraws descriptor admission at a turn boundary before reading or starting actors", async () => {
    const abort = new AbortController();
    let reads = 0;
    await expect(prepareWgpuPluginModules(emptyPluginCatalog, admitWgpuPluginModules(pluginModulesFixture.valid, pluginModulesFixture.baseUrl), authoredReceiptSource, { signal: abort.signal, yieldTurn: async () => abort.abort(), readDescriptor: async id => { reads++; return describedModule(id); } })).rejects.toThrow();
    expect(reads).toBe(0);
  });

  const absoluteDeadline = descriptorLiveness.cases.find(row => row.reason === "deadline")!;
  it("withdraws a stalled WGPU descriptor at the caller's remaining deadline", async () => {
    vi.useFakeTimers();
    const parent = new AbortController();
    try {
      const start = Date.now();
      const entered = Promise.withResolvers<AbortSignal>();
      const modules = admitWgpuPluginModules(pluginModulesFixture.valid.slice(0, 1), pluginModulesFixture.baseUrl);
      const outcome = prepareWgpuPluginModules(emptyPluginCatalog, modules, authoredReceiptSource, {
        signal: parent.signal,
        now: Date.now,
        deadlineMs: start + absoluteDeadline.deadlineMs,
        readDescriptor: async (_id, _url, _receipt, signal) => {
          entered.resolve(signal!);
          return new Promise(() => {});
        },
      }).catch(error => error);
      const signal = await entered.promise;
      await vi.advanceTimersByTimeAsync(absoluteDeadline.expectedAt - 1);
      expect(signal.aborted).toBe(false);
      await vi.advanceTimersByTimeAsync(1);
      expect(signal.aborted).toBe(true);
      expect(await outcome).toMatchObject({ message: expect.stringContaining(absoluteDeadline.reason) });
      expect(vi.getTimerCount()).toBe(0);
    } finally { parent.abort(); vi.useRealTimers(); }
  });

  it("refuses an invalid replacement registry before retiring its existing owner", async () => {
    installBrowserRuntime();
    mountRoots();
    const dispose = await bootFrameworkOsWgpu({ extensionStoreConfigured: false, catalog: emptyCatalogRows, rootId: fixture.roots[0]!.id });
    cleanups.push(dispose);
    const worker = MountWorker.owners[0]!;
    await expect(bootFrameworkOsWgpu({ extensionStoreConfigured: false, catalog: emptyCatalogRows, rootId: fixture.roots[0]!.id, plugins: pluginModulesFixture.semanticInvalid[0] })).rejects.toThrow();
    expect(MountWorker.owners).toHaveLength(1);
    expect(worker.messages.some(message => message.kind === "close")).toBe(false);
  });
});


it("matches neutral public React registry omission and unfiltered primary selection", async () => {
  installBrowserRuntime();
  mountRoots();
  for (const row of pluginModulesFixture.libraryDefaults) {
    const dispose = await bootFrameworkOsWgpu({ extensionStoreConfigured: false, catalog: emptyCatalogRows, rootId: fixture.roots[0]!.id, plugin: "plugin" in row ? row.plugin : undefined, plugins: row.supplied ? pluginModulesFixture.valid : undefined });
    cleanups.push(dispose);
    const boot = MountWorker.owners.at(-1)!.messages.find(message => message.kind === "boot");
    expect(boot.plugins).toHaveLength(row.expectedCount);
    expect(boot.descriptor.pluginVariant).toBe(row.expectedPrimary);
    expect(boot.pluginRegistrySelection).toBe(row.expectedSelection);
    await dispose();
  }
});


const browserTurn = () => new Promise<void>(resolve => setTimeout(resolve, 0));

describe("public WGPU boot progress and cancellation", () => {


  it("refuses pre-aborted ownership before touching DOM or allocating a Worker", async () => {
    installBrowserRuntime();
    const root = mountRoots()[0]!;
    root.textContent = "existing owned DOM";
    const abort = new AbortController();
    abort.abort();
    const outcome = await bootFrameworkOsWgpu({ extensionStoreConfigured: false, catalog: emptyCatalogRows, rootId: root.id }, { signal: abort.signal }).then(dispose => { cleanups.push(dispose); return undefined; }, error => error);
    expect(outcome?.name).toBe("AbortError");
    expect(MountWorker.owners).toHaveLength(bootLifecycle.cancellation[0]!.expectedWorkers);
    expect(root.textContent).toBe("existing owned DOM");
  });

  it("publishes only bounded owned progress and isolates callback faults", async () => {
    installBrowserRuntime();
    mountRoots();
    const events: { stage: string; progress: number }[] = [];
    const dispose = await bootFrameworkOsWgpu({ extensionStoreConfigured: false, catalog: emptyCatalogRows, rootId: fixture.roots[0]!.id }, { onProgress: event => { events.push({ stage: event.stage, progress: event.progress }); if (event.stage === "plugin-graph") throw new Error("observer fault"); } });
    cleanups.push(dispose);
    expect(events).toEqual(bootLifecycle.progress);
    await dispose();
    const worker = MountWorker.owners[0]!;
    worker.onmessage?.({ data: { kind: "boot-progress", lifecycle: worker.messages[0]!.lifecycle, stage: "retired", progress: 1, worker: {} } } as MessageEvent);
    expect(events).toEqual(bootLifecycle.progress);
  });

  it("refuses out-of-contract Worker progress before publishing to the embedder", async () => {
    installBrowserRuntime();
    mountRoots();
    MountWorker.holdBoot = true;
    const events: { stage: string; progress: number }[] = [];
    const pending = bootFrameworkOsWgpu({ extensionStoreConfigured: false, catalog: emptyCatalogRows, rootId: fixture.roots[0]!.id }, { onProgress: event => events.push(event) });
    await browserTurn();
    const worker = MountWorker.owners[0]!;
    try {
      for (const event of [{ stage: "", progress: 0 }, { stage: "x".repeat(513), progress: 0 }, { stage: "boot", progress: -1 }, { stage: "boot", progress: 2 }, { stage: "boot", progress: NaN }, { stage: "boot", progress: Infinity }]) {
        worker.onmessage?.({ data: { kind: "boot-progress", lifecycle: worker.messages[0]!.lifecycle, ...event, worker: { degraded: false, recordedOverruns: 0, sustainedOverruns: 0, worstStepMs: 0, worstStepSite: "" } } } as MessageEvent);
      }
      expect(events.map(({ stage, progress }) => ({ stage, progress }))).toEqual(bootLifecycle.progress);
    } finally {
      MountWorker.holdBoot = false;
      worker.acknowledgeBoot();
      cleanups.push(await pending);
    }
  });

  it("rejects cancelled pending boot only after its owned Worker acknowledges retirement", async () => {
    installBrowserRuntime();
    mountRoots();
    MountWorker.holdBoot = true;
    MountWorker.holdClose = true;
    const abort = new AbortController();
    let settled = false;
    const pending = bootFrameworkOsWgpu({ extensionStoreConfigured: false, catalog: emptyCatalogRows, rootId: fixture.roots[0]!.id }, { signal: abort.signal }).then(dispose => { cleanups.push(dispose); settled = true; return undefined; }, error => { settled = true; return error; });
    await browserTurn();
    const worker = MountWorker.owners[0]!;
    try {
      abort.abort();
      await browserTurn();
      expect(worker.messages.some(message => message.kind === "close")).toBe(true);
      expect(settled).toBe(false);
      worker.acknowledgeClose();
      expect((await pending)?.name).toBe("AbortError");
      expect(worker.terminated).toBe(true);
    } finally {
      MountWorker.holdBoot = false;
      MountWorker.holdClose = false;
      worker.acknowledgeBoot();
      if (worker.messages.some(message => message.kind === "close")) worker.acknowledgeClose();
      await pending;
    }
  });

  it("settles pagehide cancellation after retiring a pending owned Worker", async () => {
    installBrowserRuntime();
    mountRoots();
    MountWorker.holdBoot = true;
    MountWorker.holdClose = true;
    let settled = false;
    let outcome: unknown;
    const pending = bootFrameworkOsWgpu({ extensionStoreConfigured: false, catalog: emptyCatalogRows, rootId: fixture.roots[0]!.id }).then(dispose => { cleanups.push(dispose); settled = true; }, error => { outcome = error; settled = true; });
    await browserTurn();
    const worker = MountWorker.owners[0]!;
    try {
      window.dispatchEvent(new Event("pagehide"));
      await browserTurn();
      expect(worker.messages.some(message => message.kind === "close")).toBe(true);
      expect(settled).toBe(false);
      worker.acknowledgeClose();
      await browserTurn();
      expect(settled).toBe(true);
      expect(outcome).toMatchObject({ name: "AbortError" });
      await pending;
    } finally {
      MountWorker.holdBoot = false;
      MountWorker.holdClose = false;
      worker.acknowledgeBoot();
      worker.acknowledgeClose();
    }
  });

  it("withdraws a pending prior owner and cancels queued replacement without creating another Worker", async () => {
    installBrowserRuntime();
    mountRoots();
    MountWorker.holdBoot = true;
    MountWorker.holdClose = true;
    const first = bootFrameworkOsWgpu({ extensionStoreConfigured: false, catalog: emptyCatalogRows, rootId: fixture.roots[0]!.id }).then(dispose => { cleanups.push(dispose); return undefined; }, error => error);
    await browserTurn();
    const worker = MountWorker.owners[0]!;
    const abort = new AbortController();
    const second = bootFrameworkOsWgpu({ extensionStoreConfigured: false, catalog: emptyCatalogRows, rootId: fixture.roots[0]!.id }, { signal: abort.signal }).then(dispose => { cleanups.push(dispose); return undefined; }, error => error);
    try {
      await browserTurn();
      expect(worker.messages.some(message => message.kind === "close")).toBe(true);
      abort.abort();
      expect(MountWorker.owners).toHaveLength(bootLifecycle.cancellation[2]!.expectedWorkers);
      worker.acknowledgeClose();
      expect((await first)?.name).toBe("AbortError");
      expect((await second)?.name).toBe("AbortError");
      expect(MountWorker.owners).toHaveLength(1);
    } finally {
      MountWorker.holdBoot = false;
      MountWorker.holdClose = false;
      worker.acknowledgeBoot();
      if (worker.messages.some(message => message.kind === "close")) worker.acknowledgeClose();
      await first;
      await second;
    }
  });

  it("retires a ready owned root on abort with the React unmount oracle", async () => {
    installBrowserRuntime();
    const root = mountRoots()[0]!;
    const oracle = createRoot(root);
    oracle.render(createElement("canvas"));
    await vi.waitFor(() => expect(root.querySelector("canvas")).not.toBeNull());
    oracle.unmount();
    expect(root.childElementCount).toBe(0);
    const abort = new AbortController();
    const dispose = await bootFrameworkOsWgpu({ extensionStoreConfigured: false, catalog: emptyCatalogRows, rootId: root.id }, { signal: abort.signal });
    cleanups.push(dispose);
    abort.abort();
    await browserTurn();
    expect(MountWorker.owners[0]!.terminated).toBe(true);
    expect(root.childElementCount).toBe(0);
  });
});


describe("admitted General empty React mounts", () => {
  it("renders two idle real ShellHosts and retires only the selected root", async () => {
    installBrowserRuntime();
    const roots = mountRoots();
    const mounts = [];
    for (const [index, root] of roots.entries()) {
      const mounted = await bootFrameworkOs({ catalog: emptyCatalogRows, rootId: root.id, locks: { locale: index === 0 ? "en" : "de" } }, { backboneWorkerFactory: () => new MountWorker("https://example.test/backbone.js", { type: "module" }) as unknown as Worker, hostPorts: { catalogAdmission: { admit: admitPluginCatalogV1, catalogOf: pluginCatalogV1 } } });
      mounts.push(mounted);
      cleanups.push(() => mounted.dispose());
    }
    await untilShellsReady(roots);
    mounts[0]!.dispose();
    expect(roots[0]!.childElementCount).toBe(0);
    expect(roots[1]!.querySelector("[data-shell-ready]")).not.toBeNull();
  });

  it("installs the wasm bindings port for the shell's lifetime and the session loaders read exactly that port", async () => {
    installBrowserRuntime();
    await expect(createEditorSession()).rejects.toThrow("wasm-bindings-absent");
    const surface = vi.fn(async () => ({ default: async () => undefined, RasterSession: class RasterStub {}, MapSession: class MapStub {}, TerrainSession: class TerrainStub {} }));
    const bindings = { surface, flow: vi.fn(), editor: vi.fn(), nodeGraph: vi.fn() } as unknown as WasmBindingsV1;
    const root = mountRoots()[0]!;
    const mounted = await bootFrameworkOs({ catalog: emptyCatalogRows, rootId: root.id, locks: { locale: "en" } }, { backboneWorkerFactory: () => new MountWorker("https://example.test/backbone.js", { type: "module" }) as unknown as Worker, hostPorts: { catalogAdmission: { admit: admitPluginCatalogV1, catalogOf: pluginCatalogV1 }, wasmBindings: bindings } });
    cleanups.push(() => mounted.dispose());
    await untilShellsReady([root]);
    await expect(createRasterSession()).resolves.toBeInstanceOf(Object);
    expect(surface).toHaveBeenCalledTimes(1);
    mounted.dispose();
    await expect(createEditorSession()).rejects.toThrow("wasm-bindings-absent");
  });

  it("never asks the plugin distribution port for a hub source while no hub is configured", async () => {
    installBrowserRuntime();
    const hubPluginSource = vi.fn(() => null);
    const root = mountRoots()[0]!;
    const mounted = await bootFrameworkOs({ catalog: emptyCatalogRows, rootId: root.id, locks: { locale: "en" } }, { backboneWorkerFactory: () => new MountWorker("https://example.test/backbone.js", { type: "module" }) as unknown as Worker, hostPorts: { catalogAdmission: { admit: admitPluginCatalogV1, catalogOf: pluginCatalogV1 }, pluginDistribution: { extensionRoute: "/rhu3-extension-modules", hubPluginSource } } });
    cleanups.push(() => mounted.dispose());
    await untilShellsReady([root]);
    expect(hubPluginSource).not.toHaveBeenCalled();
  });
});


declare module "vitest" {
  export interface ProvidedContext {
    embeddedBootRenderer: "react" | "wgpu";
  }
}

describe("actual admitted General Dev receiving", () => {
  it("boots an explicit empty variant without generated session authority", async () => {
    const { default: rows } = await import("@semio-tech/plugin-registry/testing/fixtures/composition.json");
    const input = rows.cases.find(row => row.id === rows.devBoot.case)!.input;
    const operation = new AbortController(), events: { completed: number; total: number; work: number }[] = [], admission = { maxBytes: 2097152, maxRows: 128, maxEdges: 4096, maxWork: 65536, deadlineMs: performance.now() + 30000, now: () => performance.now(), cancelled: () => operation.signal.aborted, progress: (event: { completed: number; total: number; work: number }) => events.push(event) };
    installBrowserRuntime();
    const root = mountRoots()[0]!; root.id = rows.devBoot.rootId;
    const capability = document.createElement("meta");
    capability.name = "semio-extension-store"; capability.content = "configured"; document.head.append(capability);
    const renderer = inject("embeddedBootRenderer");
    vi.stubEnv("VITE_SEMIO_RENDERER", renderer);
    try {
      const { bootFrameworkOsDev } = await import("@semio-tech/framework-os-dev");
      const mounted = await bootFrameworkOsDev({
        catalogRows: input as PluginCatalogRowsV1, admission, variant: rows.devBoot.variant, brands: [],
        backboneWorkerFactory: () => new MountWorker("https://example.test/backbone.js", { type: "module" }) as unknown as Worker,
      });
      cleanups.push(() => mounted.dispose());
      expect(events.some(event => event.total === 0)).toBe(true);
      if (renderer === "wgpu") {
        expect(MountWorker.owners).toHaveLength(rows.devBoot.expectedWorkers);
        expect(root.querySelector("canvas")).not.toBeNull();
        expect(MountWorker.owners[0]!.messages.find(message => message.kind === "boot").catalog).toEqual(input);
      } else {
        await untilShellsReady([root]);
      }
      await expect(bootFrameworkOsDev({ catalogRows: input as PluginCatalogRowsV1, admission, variant: rows.devBoot.missingVariant, brands: [] })).rejects.toThrow("absent");
      mounted.dispose();
      await vi.waitFor(() => {
        expect(MountWorker.owners.every(worker => worker.terminated)).toBe(true);
        expect(root.childElementCount).toBe(0);
      });
    } finally { capability.remove(); vi.unstubAllEnvs(); }
  });
});

describe("shared descriptor request liveness", () => {
  it("matches the neutral schema and independently computed deadlines", () => {
    expect(new AjvDraft07({ strict: false }).compile(descriptorLivenessSchema)(descriptorLiveness)).toBe(true);
    for (const row of descriptorLiveness.cases) {
      let idleAt = row.idleMs;
      for (const beat of row.heartbeats) {
        expect(beat).toBeLessThan(Math.min(idleAt, row.deadlineMs));
        idleAt = beat + row.idleMs;
      }
      expect(row.expectedAt).toBe(Math.min(idleAt, row.deadlineMs));
      expect(row.reason).toBe(idleAt < row.deadlineMs ? "idle timeout" : "deadline");
    }
  });
  it.each(descriptorLiveness.cases)("withdraws at $name", async ({ idleMs, deadlineMs, heartbeats, expectedAt, reason }) => {
    vi.useFakeTimers();
    try {
      let beat = () => {}, stoppedAt = -1;
      const start = Date.now();
      const outcome = withDescriptorLivenessV1((signal, progress) => {
        beat = progress;
        signal.addEventListener("abort", () => { stoppedAt = Date.now() - start; });
        return new Promise(() => {});
      }, undefined, { idleMs, deadlineMs }).catch(error => error);
      await vi.advanceTimersByTimeAsync(0);
      let elapsed = 0;
      for (const at of heartbeats) {
        await vi.advanceTimersByTimeAsync(at - elapsed);
        beat();
        elapsed = at;
      }
      await vi.advanceTimersByTimeAsync(expectedAt - elapsed);
      expect(await outcome).toMatchObject({ message: expect.stringContaining(reason) });
      expect(stoppedAt).toBe(expectedAt);
      expect(vi.getTimerCount()).toBe(0);
    } finally { vi.useRealTimers(); }
  });

  it("retains the schema defaults while progress cannot extend the maximum", async () => {
    vi.useFakeTimers();
    try {
      let beat = () => {};
      const limits = pluginModulesSchema["x-semio-admission"];
      const pending = withDescriptorLivenessV1((_signal, progress) => { beat = progress; return new Promise(() => {}); }).catch(error => error);
      await vi.advanceTimersByTimeAsync(0);
      let elapsed = 0;
      while (elapsed + limits.descriptorReadIdleMilliseconds - 1 < limits.descriptorReadMaximumMilliseconds) {
        await vi.advanceTimersByTimeAsync(limits.descriptorReadIdleMilliseconds - 1);
        elapsed += limits.descriptorReadIdleMilliseconds - 1;
        beat();
      }
      await vi.advanceTimersByTimeAsync(limits.descriptorReadMaximumMilliseconds - elapsed);
      expect(await pending).toMatchObject({ message: expect.stringContaining("deadline") });
      expect(vi.getTimerCount()).toBe(0);
    } finally { vi.useRealTimers(); }
  });

  it("releases timers on success and refuses a late heartbeat", async () => {
    vi.useFakeTimers();
    try {
      let beat = () => {};
      const onProgress = vi.fn();
      expect(await withDescriptorLivenessV1(async (_, progress) => {
        beat = progress;
        return "published";
      }, undefined, { onProgress })).toBe("published");
      beat();
      expect(onProgress).not.toHaveBeenCalled();
      expect(vi.getTimerCount()).toBe(0);
    } finally { vi.useRealTimers(); }
  });

  it("withdraws a reader that ignores its signal when its parent cancels", async () => {
    const parent = new AbortController();
    const reason = new Error("owner retired");
    const pending = withDescriptorLivenessV1(() => new Promise(() => {}), parent.signal);
    await Promise.resolve();
    parent.abort(reason);
    await expect(pending).rejects.toBe(reason);
  });
});
