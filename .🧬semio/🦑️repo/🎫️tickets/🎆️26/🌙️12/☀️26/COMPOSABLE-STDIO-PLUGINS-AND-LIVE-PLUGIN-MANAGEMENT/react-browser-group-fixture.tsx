import React, { useState } from "react";
import { createRoot } from "react-dom/client";
import { usePluginLifecycle } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/🟦️.ts";
import { useThemeDriverSettings } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎨️theme-driver-settings/🟦️.tsx";
import { PluginOperationSetV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧵️backbone-worker/🔧️plugin-install-state/🔀️operations/🟦️.ts";
import { pluginHandleHasActiveWorkV1, type loadPluginModule } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧩️module-loader/🟦️.ts";
import { getActivationRegistry, pluginRuntimeShardTestStateV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🛰️runtime-singletons/🟦️.ts";
import { syncShellLabelLocale } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import type { PluginSourceEvent } from "@semio-tech/framework";

type Entry = { pluginId: string; version: string; moduleUrl: string; tags: string[]; sourceRebuiltAt?: number; dependencies: { pluginId: string; version: string }[] };
type Handle = Awaited<ReturnType<typeof loadPluginModule>>;
type Resident = { handle: Handle; manifest: Handle["manifest"] };
const loadedPluginsRef = { current: [] as Resident[] };
const pluginStatusById: Record<string, string> = {};
const disposed: string[] = [];
pluginRuntimeShardTestStateV1().sharedShardClient = Object.freeze({}) as never;
const activationRegistry = getActivationRegistry();
const replacements: string[][] = [];
const pluginModuleUrlByIdRef = { current: new Map<string, string>() };
let renderState = () => {};
const roster = () => loadedPluginsRef.current.map(({ manifest }) => manifest.pluginId + "@" + manifest.version).sort();
const sourceListeners = new Set<(event: PluginSourceEvent) => void>();
const announce = (events: readonly PluginSourceEvent[]) => { for (const event of events) for (const listener of sourceListeners) listener(event); };
const pluginSource = {
  id: "fixture",
  subscribe(listener: (event: PluginSourceEvent) => void) {
    sourceListeners.add(listener);
    return () => { sourceListeners.delete(listener); };
  },
  async list(signal?: AbortSignal): Promise<Entry[]> {
    const response = await fetch("/fixture/catalog", { signal });
    if (!response.ok) throw new Error("Fixture catalog unavailable");
    return response.json();
  },
  async acquireModule(id: string, _stamp: number | undefined, options: { signal: AbortSignal }) {
    const listing = (await this.list(options.signal)).find(row => row.pluginId === id);
    if (!listing) throw new Error("Fixture module is unavailable");
    return { moduleUrl: listing.moduleUrl, rebuiltAt: 0, sourceRebuiltAt: listing.sourceRebuiltAt };
  },
};
const catalog = { plugins: [], extensions: [] };
const fixture = {
  catalog, pluginSource, pluginModuleUrlByIdRef, loadedPluginsRef, pluginStatusById,
  registry: [], hubPluginSource: null, extensionRegistry: [], pluginInstallProgressById: {},
  notePluginInstallProgress() {},
  pluginOpInFlightRef: { current: new PluginOperationSetV1() },
  pluginInstallAbortsRef: { current: new Map() },
  pluginArtifactRebuiltAtRef: { current: new Map() },
  sessionRef: { current: null },
  directoryHomeOwnerRef: { current: null },
  backboneWorkerRef: { current: null },
  contributorInstancesRef: { current: new Map() },
  uiLocaleRef: { current: "en" },
  uiTerminologyRef: { current: "default" },
  extraWindowInstancesRef: { current: [] },
  recordPluginArtifactRebuiltAt() {},
  dispatch(action: { type: string; pluginId: string; value: string }) {
    if (action.type === "REPLACE_LOADED_PLUGINS") replacements.push(roster());
    if (action.type === "SET_PLUGIN_STATUS") fixture.pluginStatusById = { ...fixture.pluginStatusById, [action.pluginId]: action.value };
    renderState();
  },
};
const core = {
  fixture, pluginModuleUrlByIdRef,
  scope: { storage: new Map() },
  openDocumentSessionsRef: { current: new Map() },
  sealedInstancesRef: { current: { forget(handle: Handle) { disposed.push(handle.pluginId + "@" + handle.manifest.version); } } },
  persistProgramDocumentRef: { current: async () => {} },
  showTransientNoticeRef: { current: () => {} },
  admitProgramRetirementRef: { current: async (_owners: unknown, current: () => boolean) => ({
    current, release() {},
    retire: async (commit?: () => void) => { if (!current()) return false; commit?.(); return true; },
  }) },
};
const registryEntry = (pluginId: string) => activationRegistry.manifestFor(pluginId)?.moduleUrl ?? null;
const activate = activationRegistry.activate.bind(activationRegistry);
let opening: { pluginId: string; fail: () => void; wait: Promise<never>; done: Promise<string> } | undefined;
activationRegistry.activate = (pluginId, ...args) => opening?.pluginId === pluginId ? opening.wait : activate(pluginId, ...args);
function startOpening(pluginId: string): void {
  const handle = loadedPluginsRef.current.find(row => row.handle.pluginId === pluginId)?.handle;
  if (!handle || opening) throw new Error("Cannot start fixture application opening");
  const { promise: wait, reject } = Promise.withResolvers<never>();
  const done = handle.createApp("fixture-app").then(() => "unexpected success", error => String(error));
  opening = { pluginId, wait, fail: () => reject(new Error("fixture application opening refused")), done };
}
async function settleOpening(): Promise<string> {
  if (!opening) throw new Error("Fixture application opening missing");
  const held = opening;
  held.fail();
  try { return await held.done; } finally { opening = undefined; }
}
const activeWork = (pluginId: string): boolean => {
  const handle = loadedPluginsRef.current.find(row => row.handle.pluginId === pluginId)?.handle;
  return !!handle && pluginHandleHasActiveWorkV1(handle);
};
let resumeDisposal: (() => void) | undefined;
function holdDisposals(pluginIds: readonly string[]): void {
  const { promise, resolve } = Promise.withResolvers<void>();
  resumeDisposal = resolve;
  for (const pluginId of pluginIds) {
    const handle = loadedPluginsRef.current.find(row => row.handle.pluginId === pluginId)?.handle;
    if (!handle) throw new Error(`Fixture owner missing for ${pluginId}`);
    const dispose = handle.dispose.bind(handle);
    Object.defineProperty(handle, "dispose", { value: async () => { await promise; await dispose(); } });
  }
}
let releaseForeign: (() => void) | undefined;
let releaseOperation: (() => void) | undefined;
function holdOperation(pluginId: string): void {
  if (releaseOperation) throw new Error("A fixture operation is already held");
  const claim = fixture.pluginOpInFlightRef.current.tryClaim(pluginId);
  if (!claim) throw new Error("Cannot hold fixture operation");
  releaseOperation = () => { claim.release(); releaseOperation = undefined; };
}
const registerForeign = () => { releaseForeign = activationRegistry.registerManifest({ pluginId: "video-live", moduleUrl: "/fixture/foreign.mjs", caps: [] }); };
let reloadSingle: ReturnType<typeof usePluginLifecycle>["reloadPlugin"];
let changeGroup: ReturnType<typeof usePluginLifecycle>["changePluginGroup"];
let suppressedIds: ReturnType<typeof usePluginLifecycle>["suppressedPluginIdsRef"];
let discovered: ReturnType<typeof usePluginLifecycle>["discoveredGroupEntries"];
let groupRefreshState: ReturnType<typeof usePluginLifecycle>["groupRefreshState"];
Reflect.set(window, "reactPluginGroupFixture", { roster, replacements, disposed, registryEntry, registerForeign, releaseForeign: () => releaseForeign?.(), reloadSingle: (id: string) => reloadSingle(id), startOpening, settleOpening, activeWork, holdDisposals, resumeDisposal: () => resumeDisposal?.(), holdOperation, releaseOperation: () => releaseOperation?.(), changeGroup: (...args: Parameters<typeof changeGroup>) => changeGroup(...args), isSuppressed: (id: string) => suppressedIds.current.has(id), sourceEntry: (id: string) => discovered.find(entry => entry.pluginId === id), refreshState: () => groupRefreshState, announce });
await syncShellLabelLocale("en");
function App() {
  const [, tick] = useState(0);
  renderState = () => tick(count => count + 1);
  const lifecycle = usePluginLifecycle(core as never);
  reloadSingle = lifecycle.reloadPlugin;
  changeGroup = lifecycle.changePluginGroup;
  suppressedIds = lifecycle.suppressedPluginIdsRef;
  discovered = lifecycle.discoveredGroupEntries;
  groupRefreshState = lifecycle.groupRefreshState;
  const settings = useThemeDriverSettings({ ...core, ...lifecycle } as never);
  const panel = settings.frameworkSettingsTab.children.at(-1);
  if (!panel || !("trees" in panel)) throw new Error("Expected the real group tree");
  const tree = panel.trees[0]?.tree;
  if (!tree || !("resolveTree" in tree)) throw new Error("Expected the real group sections");
  return <main><input aria-label="Retained document text" /><output aria-label="Resident plugin modules">{roster().join(", ")}</output>
    {tree.resolveTree().sections.map(section => <section key={section.id} aria-label={String(section.label ?? section.id)}>{section.items?.map(item => <div key={item.id}>{item.control ?? item.label}</div>)}</section>)}
  </main>;
}
createRoot(document.querySelector("#root")!).render(<App />);
