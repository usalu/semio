/** 🔁️ Actual switch, reload and uninstall callbacks use captured retirement admission. */
import { act, cleanup, renderHook } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import replacementOwnership from "./staged-replacement.json" with { type: "json" };
import { usePluginInstallCallbacks } from "../../🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/🧱️lifecycle-state-and-install/🟦️.ts";
import { usePluginReloadCallbacks } from "../../🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/🔄️reload-and-extension-callbacks/🟦️.ts";
import { captureStagedPluginReplacementBatchV1, stagePluginReplacementV1 } from "../../🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/🔄️reload-and-extension-callbacks/staged-replacement.ts";
import { useSwitchPluginAppState } from "../../🧱️elements/🏛️ShellHost/🛫️spawned-session/🟠️switch-plugin-app/🟦️.ts";
import { createSessionAppSwitchGateV1, createSealedInstanceLedgerV1 } from "../../🧱️elements/🏛️ShellHost/🔀️surface-switch/🟦️.ts";
import { panelJsonFromState } from "../../🧱️elements/🛠️ShellHelpers/📌️panel/🟦️.ts";
import { createRequestActor, type PluginHandleScope } from "../../🧱️elements/🔌️PluginRuntime/🪢️handle-scope/🟦️.ts";
const moduleState = vi.hoisted(() => ({ candidate: null as unknown, capture: vi.fn(), publish: () => {}, candidates: new Map<string, unknown>() }));
vi.mock("../../🧱️elements/🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx", async original => ({ ...await original<object>(), preparePluginModuleResilient: async (id: string) => ({ handle: moduleState.candidates.get(id) ?? moduleState.candidate, publish: moduleState.publish }) }));
vi.mock("../../🧱️elements/🔌️PluginRuntime/🧩️module-loader/🟦️.ts", async original => ({
  ...await original<object>(),
  capturePreparedPluginModuleBatchV1: (modules: readonly { publish(): void }[], predecessors: readonly object[]) => {
    moduleState.capture(predecessors);
    return { publish: () => modules.forEach(module => module.publish()) };
  },
}));
afterEach(() => { cleanup(); moduleState.candidates.clear(); });
it("keeps request actors distinct across handle generations", async () => {
  const registry = { activate: vi.fn(async () => {}), cancel: vi.fn() };
  const scope = () => ({ pluginId: "stdio", registry, state: { disposing: false, requestActor: null } }) as unknown as PluginHandleScope;
  const old = createRequestActor(scope()), next = createRequestActor(scope());
  const oldId = await old.ensureRequestActor(), nextId = await next.ensureRequestActor();
  expect(oldId).not.toBe(nextId);
  await old.retireRequestActor();
  expect(registry.cancel).toHaveBeenCalledWith(oldId); expect(registry.cancel).not.toHaveBeenCalledWith(nextId);
});
it("does not activate a request actor before its generation is published", async () => {
  const registry = { activate: vi.fn(async () => {}), cancel: vi.fn() };
  const scope = { pluginId: "stdio", registry, state: { disposing: false, requestActor: null } } as unknown as PluginHandleScope;
  const actor = createRequestActor(scope, () => false);
  await expect(actor.ensureRequestActor()).rejects.toThrow("plugin-handle.unpublished");
  expect(registry.activate).not.toHaveBeenCalled();
});
function setup() {
  const events: string[] = [];
  const apps = ["before", "after"].map(id => ({ id, modes: [], windowKinds: [], breadcrumb: [] }));
  const handle = { pluginId: "stdio", createApp: vi.fn(async () => { events.push("create"); return 8; }), destroyApp: vi.fn(async () => { events.push("destroy"); }), dispose: vi.fn(async () => { events.push("dispose-old"); }) };
  const candidate = { ...handle, dispose: vi.fn(async () => { events.push("dispose-candidate"); }), manifest: { apps, version: "1" } };
  moduleState.capture.mockReset();
  moduleState.candidate = candidate;
  moduleState.publish = () => { events.push("publish"); };
  const host = { pluginId: "stdio", instanceId: 7, app: apps[0]!, viewState: {} };
  const sessionRef = { current: host as typeof host | null }, loadedPluginsRef = { current: [{ handle, manifest: { apps, version: "1" } }] };
  const retire = vi.fn(async (commit?: () => void) => { events.push("retire"); commit?.(); return true; }), release = vi.fn();
  const admission = { current: () => sessionRef.current === host, retire, release };
  const admit = vi.fn(async (_owners: unknown, _current: () => boolean) => admission);
  const dispatch = vi.fn((event: { type: string; value?: unknown }) => { events.push(event.type); if (event.type === "SET_SESSION") sessionRef.current = (typeof event.value === "function" ? event.value(sessionRef.current) : event.value) as typeof host | null; });
  const options = {
    suppressedPluginIdsRef: { current: new Set<string>() }, core: { scope: { storage: new Map<string, string>() }, persistProgramDocumentRef: { current: vi.fn() }, sealedInstancesRef: { current: createSealedInstanceLedgerV1() }, admitProgramRetirementRef: { current: admit } }, pluginOpInFlightRef: { current: new Set<string>() }, loadedPluginsRef, sessionRef, dispatch,
    pluginSource: { id: "dev", acquireModule: vi.fn(async (..._args: unknown[]) => ({ moduleUrl: "module", rebuiltAt: 1 })) }, installPlugin: vi.fn(), directoryHomeOwnerRef: { current: null }, backboneWorkerRef: { current: null }, retireDirectoryHomeOwner: vi.fn(), contributorInstancesRef: { current: new Map() }, hostMode: false,
    pluginModuleUrlByIdRef: { current: new Map() }, pluginArtifactRebuiltAtRef: { current: new Map() }, recordPluginArtifactRebuiltAt: vi.fn(), establishPrimarySession: vi.fn(async () => {}), primaryPluginId: "host", catalog: { extensions: [] }, uiLocaleRef: { current: "en" }, uiTerminologyRef: { current: "default" }, extraWindowInstancesRef: { current: [] },
  };
  return { events, apps, handle, candidate, host, sessionRef, loadedPluginsRef, retire, release, admit, dispatch, options };
}
for (const row of replacementOwnership) it(row.name, async () => {
  const view = setup();
  const staged = await stagePluginReplacementV1(view.options.pluginSource as unknown as Parameters<typeof stagePluginReplacementV1>[0], "stdio", undefined, new AbortController().signal);
  expect(view.events).not.toContain("publish");
  const outcomes = [];
  for (const step of row.steps) {
    try {
      if (step === "publish") captureStagedPluginReplacementBatchV1([staged], [view.handle as unknown as typeof staged.handle]).publish();
      else if (step === "dispose-together") await Promise.all([staged.dispose(), staged.dispose()]);
      else await staged.dispose();
      outcomes.push("ok");
    } catch {
      outcomes.push("refused");
    }
  }
  expect(outcomes).toEqual(row.outcomes);
  expect(view.events.filter(event => event === "publish")).toHaveLength(row.published);
  expect(view.candidate.dispose).toHaveBeenCalledTimes(row.disposed);
});
it("reload Keep disposes its candidate and preserves all old instances and the module", async () => {
  const view = setup(); view.admit.mockResolvedValue(null as never);
  const hook = renderHook(() => usePluginReloadCallbacks(view.options as unknown as Parameters<typeof usePluginReloadCallbacks>[0]));
  let outcome: unknown; await act(async () => { outcome = await hook.result.current.reloadPlugin("stdio"); });
  expect(outcome).toBe("refused");
  expect(view.admit).toHaveBeenCalledTimes(1); expect(view.handle.destroyApp).not.toHaveBeenCalled(); expect(view.handle.dispose).not.toHaveBeenCalled(); expect(view.candidate.dispose).toHaveBeenCalledTimes(1); expect(view.sessionRef.current).toBe(view.host);
  expect(view.events).not.toContain("publish");
  expect(view.options.pluginOpInFlightRef.current.size).toBe(0);
  expect(view.dispatch.mock.calls.some(([event]) => event.type === "SET_PLUGIN_SUPERVISOR" && event.value === "crashed")).toBe(false);
});
it("reload forwards cancellation and stops before retirement", async () => {
  const view = setup(); const abort = new AbortController();
  view.admit.mockImplementation(async () => { abort.abort(); return { current: () => true, retire: view.retire, release: view.release }; });
  const hook = renderHook(() => usePluginReloadCallbacks(view.options as unknown as Parameters<typeof usePluginReloadCallbacks>[0]));
  let outcome: unknown; await act(async () => { outcome = await hook.result.current.reloadPlugin("stdio", undefined, abort.signal); });
  expect(outcome).toBe("cancelled");
  expect(view.options.pluginSource.acquireModule.mock.calls[0]?.[2]).toEqual({ signal: abort.signal });
  expect(view.retire).not.toHaveBeenCalled(); expect(view.candidate.dispose).toHaveBeenCalledTimes(1); expect(view.handle.dispose).not.toHaveBeenCalled(); expect(view.release).toHaveBeenCalledTimes(1);
  expect(view.events).not.toContain("publish");
});
it("candidate cleanup failure preserves the predecessor and refusal outcome", async () => {
  const view = setup(); view.admit.mockResolvedValue(null as never); view.candidate.dispose.mockRejectedValueOnce(new Error("cleanup failed"));
  const hook = renderHook(() => usePluginReloadCallbacks(view.options as unknown as Parameters<typeof usePluginReloadCallbacks>[0]));
  let outcome: unknown; await act(async () => { outcome = await hook.result.current.reloadPlugin("stdio"); });
  expect(outcome).toBe("refused"); expect(view.candidate.dispose).toHaveBeenCalledTimes(1); expect(view.handle.dispose).not.toHaveBeenCalled(); expect(view.sessionRef.current).toBe(view.host);
  expect(view.dispatch.mock.calls.some(([event]) => event.type === "SET_PLUGIN_STATUS" && event.value === "loaded")).toBe(true);
});
it("reload reports an in-flight operation and an acquisition failure", async () => {
  const view = setup(); const hook = renderHook(() => usePluginReloadCallbacks(view.options as unknown as Parameters<typeof usePluginReloadCallbacks>[0]));
  view.options.pluginOpInFlightRef.current.add("stdio");
  let outcome: unknown; await act(async () => { outcome = await hook.result.current.reloadPlugin("stdio"); });
  expect(outcome).toBe("in-flight"); expect(view.options.pluginSource.acquireModule).not.toHaveBeenCalled();
  view.options.pluginOpInFlightRef.current.delete("stdio");
  view.options.pluginSource.acquireModule.mockRejectedValueOnce(new Error("unavailable"));
  await act(async () => { outcome = await hook.result.current.reloadPlugin("stdio"); });
  expect(outcome).toBe("failed"); expect(view.retire).not.toHaveBeenCalled(); expect(view.handle.dispose).not.toHaveBeenCalled();
});
it("keeps a suppressed reload suppressed while acquisition is pending and after failure", async () => {
  const view = setup(); view.options.suppressedPluginIdsRef.current.add("stdio");
  let release!: () => void; const held = new Promise<void>(resolve => { release = resolve; });
  view.options.pluginSource.acquireModule.mockImplementation(async () => { await held; throw new Error("unavailable"); });
  const hook = renderHook(() => usePluginReloadCallbacks(view.options as unknown as Parameters<typeof usePluginReloadCallbacks>[0]));
  let pending!: Promise<unknown>;
  await act(async () => { pending = hook.result.current.reloadPlugin("stdio", undefined, undefined, { selectedPluginIds: new Set(["stdio"]) }); await Promise.resolve(); });
  expect(view.options.suppressedPluginIdsRef.current.has("stdio")).toBe(true);
  await act(async () => { release(); expect(await pending).toBe("failed"); });
  expect(view.options.suppressedPluginIdsRef.current.has("stdio")).toBe(true);
  expect(view.loadedPluginsRef.current).toHaveLength(1);
});
it("explicit reloads acquire fresh local generations and preserve event timestamps", async () => {
  const view = setup(); view.admit.mockResolvedValue(null as never);
  const hook = renderHook(() => usePluginReloadCallbacks(view.options as unknown as Parameters<typeof usePluginReloadCallbacks>[0]));
  await act(async () => { await hook.result.current.reloadPlugin("stdio"); await hook.result.current.reloadPlugin("stdio"); await hook.result.current.reloadPlugin("stdio", 42); });
  const stamps = view.options.pluginSource.acquireModule.mock.calls.map(args => args[1] as number);
  expect(stamps[0]).toBeGreaterThan(0); expect(stamps[1]).toBeGreaterThan(stamps[0]!); expect(stamps[2]).toBe(42);
});
it("hub reload leaves trusted generation selection to the source", async () => {
  const view = setup(); view.options.pluginSource.id = "hub"; view.admit.mockResolvedValue(null as never);
  const hook = renderHook(() => usePluginReloadCallbacks(view.options as unknown as Parameters<typeof usePluginReloadCallbacks>[0]));
  await act(async () => { await hook.result.current.reloadPlugin("stdio"); });
  expect(view.options.pluginSource.acquireModule.mock.calls[0]?.[1]).toBeUndefined();
});
it("does not record a synthetic local generation as a build event", async () => {
  const view = setup(); const hook = renderHook(() => usePluginReloadCallbacks(view.options as unknown as Parameters<typeof usePluginReloadCallbacks>[0]));
  let outcome: unknown; await act(async () => { outcome = await hook.result.current.reloadPlugin("stdio"); });
  expect(outcome).toBe("loaded"); expect(view.options.recordPluginArtifactRebuiltAt).not.toHaveBeenCalled();
  expect(view.events.indexOf("retire")).toBeLessThan(view.events.indexOf("publish")); expect(view.events.indexOf("publish")).toBeLessThan(view.events.indexOf("UPSERT_LOADED_PLUGIN"));
  expect(moduleState.capture.mock.calls[0]?.[0]?.[0]).toBe(view.handle);
  expect(view.events.indexOf("publish")).toBeLessThan(view.events.indexOf("dispose-old"));
});
it("refuses a stale publication owner before retiring any editor", async () => {
  const view = setup();
  moduleState.capture.mockImplementationOnce(() => { throw new Error("plugin-publication.invalid-predecessor"); });
  const hook = renderHook(() => usePluginReloadCallbacks(view.options as unknown as Parameters<typeof usePluginReloadCallbacks>[0]));
  await act(async () => { expect(await hook.result.current.reloadPlugin("stdio")).toBe("failed"); });
  expect(view.admit).not.toHaveBeenCalled();
  expect(view.candidate.dispose).toHaveBeenCalledOnce();
  expect(view.handle.dispose).not.toHaveBeenCalled();
  expect(view.loadedPluginsRef.current[0]?.handle).toBe(view.handle);
});
it("uninstall Keep preserves a background editor and its module", async () => {
  const view = setup(); const spawned = { id: "guest", pluginId: "stdio", instanceId: 7, appId: "before", label: "Draft", breadcrumb: [] };
  view.sessionRef.current = { ...view.host, pluginId: "host", instanceId: 1, app: { ...view.apps[0]!, id: "home" }, viewState: { panelJson: panelJsonFromState({ spawnedApps: [spawned], activePanelTab: "main" }) } } as typeof view.host;
  view.admit.mockResolvedValue(null as never);
  const hook = renderHook(() => usePluginReloadCallbacks(view.options as unknown as Parameters<typeof usePluginReloadCallbacks>[0]));
  await act(async () => hook.result.current.uninstallPlugin("stdio"));
  expect(view.admit).toHaveBeenCalledTimes(1); expect(view.handle.dispose).not.toHaveBeenCalled(); expect(view.handle.destroyApp).not.toHaveBeenCalled(); expect(view.events).not.toContain("REMOVE_LOADED_PLUGIN");
});
it("rejects a reload with an unavailable required dependency before retiring its predecessor", async () => {
  const view = setup();
  Object.assign(view.candidate.manifest, { dependencies: [{ pluginId: "missing", version: "=1.0.0" }] });
  const hook = renderHook(() => usePluginReloadCallbacks(view.options as unknown as Parameters<typeof usePluginReloadCallbacks>[0]));
  let outcome: unknown; await act(async () => { outcome = await hook.result.current.reloadPlugin("stdio"); });
  expect(outcome).toBe("failed"); expect(view.admit).not.toHaveBeenCalled(); expect(view.candidate.dispose).toHaveBeenCalledTimes(1);
  expect(view.handle.dispose).not.toHaveBeenCalled(); expect(view.loadedPluginsRef.current[0]?.handle).toBe(view.handle); expect(view.events).not.toContain("publish");
});
it("uninstall refuses a required resident dependent", async () => {
  const view = setup(); view.sessionRef.current = null;
  const manifest = Object.assign({ ...view.candidate.manifest }, { dependencies: [{ pluginId: "stdio" }] });
  view.loadedPluginsRef.current.push({ handle: { ...view.handle, pluginId: "dependent" }, manifest });
  const hook = renderHook(() => usePluginReloadCallbacks(view.options as unknown as Parameters<typeof usePluginReloadCallbacks>[0]));
  await act(async () => hook.result.current.uninstallPlugin("stdio"));
  expect(view.admit).not.toHaveBeenCalled(); expect(view.handle.dispose).not.toHaveBeenCalled();
});
it("holds required prerequisites while replacement retirement is pending", async () => {
  const view = setup();
  Object.assign(view.candidate.manifest, { version: "2.0.0", dependencies: [{ pluginId: "dependency", version: "=1.0.0" }] });
  const dependency = { ...view.handle, pluginId: "dependency", dispose: vi.fn(async () => {}) };
  view.loadedPluginsRef.current.push({ handle: dependency, manifest: { apps: view.apps, version: "1.0.0" } });
  const hook = renderHook(() => usePluginReloadCallbacks(view.options as unknown as Parameters<typeof usePluginReloadCallbacks>[0]));
  view.admit.mockImplementation(async () => { await hook.result.current.uninstallPlugin("dependency"); return null as never; });
  await act(async () => { await hook.result.current.reloadPlugin("stdio"); });
  expect(dependency.dispose).not.toHaveBeenCalled(); expect(view.loadedPluginsRef.current.some(entry => entry.handle === dependency)).toBe(true);
});
it("rejects replacement while its prerequisite is retiring", async () => {
  const view = setup();
  Object.assign(view.candidate.manifest, { version: "2.0.0", dependencies: [{ pluginId: "dependency", version: "=1.0.0" }] });
  view.loadedPluginsRef.current.push({ handle: { ...view.handle, pluginId: "dependency" }, manifest: { apps: view.apps, version: "1.0.0" } });
  view.options.pluginOpInFlightRef.current.add("dependency");
  const hook = renderHook(() => usePluginReloadCallbacks(view.options as unknown as Parameters<typeof usePluginReloadCallbacks>[0]));
  let outcome: unknown; await act(async () => { outcome = await hook.result.current.reloadPlugin("stdio"); });
  expect(outcome).toBe("failed"); expect(view.admit).not.toHaveBeenCalled(); expect(view.candidate.dispose).toHaveBeenCalledTimes(1); expect(view.handle.dispose).not.toHaveBeenCalled();
});
it("installs required modules before publishing a local candidate", async () => {
  const view = setup();
  const makeHandle = (pluginId: string, dependencies: { pluginId: string; version: string }[] = []) => ({ pluginId, manifest: { pluginId, version: "1.0.0", apps: [], dependencies }, dispose: vi.fn(async () => {}) });
  const rootHandle = makeHandle("root", [{ pluginId: "dependency", version: "=1.0.0" }]), dependency = makeHandle("dependency");
  moduleState.candidates.set("root", rootHandle); moduleState.candidates.set("dependency", dependency);
  const source = { id: "dev", list: vi.fn(async () => []), acquireModule: vi.fn(async (id: string) => ({ moduleUrl: id, rebuiltAt: 1 })) };
  const options = { ...view.options, loadedPluginsRef: { current: [] }, registry: [{ pluginId: "root", moduleUrl: "root" }, { pluginId: "dependency", moduleUrl: "dependency" }], hubPluginSource: null, pluginSource: source, pluginInstallAbortsRef: { current: new Map() }, notePluginInstallProgress: vi.fn(), establishPrimaryWithShardRetry: vi.fn(), appId: undefined, pluginStatusById: {}, pluginInstallProgressById: {}, extensionRegistry: [] };
  const hook = renderHook(() => usePluginInstallCallbacks(options as unknown as Parameters<typeof usePluginInstallCallbacks>[0]));
  let outcome: unknown; await act(async () => { outcome = await hook.result.current.installPlugin("root"); });
  expect(outcome).toBe("loaded"); expect(options.loadedPluginsRef.current.map((entry: { handle: { pluginId: string } }) => entry.handle.pluginId)).toEqual(["dependency", "root"]);
  expect(source.acquireModule.mock.calls.map(args => args[0])).toEqual(["root", "dependency"]);
});
it("allows extension fallback acquisition when source listing fails", async () => {
  const view = setup(); const handle = { pluginId: "unlisted", manifest: { pluginId: "unlisted", version: "1.0.0", apps: [] }, dispose: vi.fn(async () => {}) };
  moduleState.candidates.set("unlisted", handle);
  const source = { id: "dev", list: vi.fn(async () => { throw new Error("unavailable list"); }), acquireModule: vi.fn(async () => ({ moduleUrl: "unlisted", rebuiltAt: 1 })) };
  const options = { ...view.options, loadedPluginsRef: { current: [] }, registry: [], hubPluginSource: null, pluginSource: source, pluginInstallAbortsRef: { current: new Map() }, notePluginInstallProgress: vi.fn(), establishPrimaryWithShardRetry: vi.fn(), appId: undefined, pluginStatusById: {}, pluginInstallProgressById: {}, extensionRegistry: [] };
  const hook = renderHook(() => usePluginInstallCallbacks(options as unknown as Parameters<typeof usePluginInstallCallbacks>[0]));
  let outcome: unknown; await act(async () => { outcome = await hook.result.current.installPlugin("unlisted"); });
  expect(outcome).toBe("missing-registry"); expect(source.acquireModule).not.toHaveBeenCalled();
  await act(async () => { outcome = await hook.result.current.installPlugin("unlisted", undefined, undefined, { allowUnlisted: true }); });
  expect(outcome).toBe("loaded"); expect(source.list).toHaveBeenCalledTimes(1); expect(source.acquireModule).toHaveBeenCalledTimes(1);
});
it("automatic installation respects suppressed prerequisites while explicit installation may restore them", async () => {
  const view = setup(); view.options.suppressedPluginIdsRef.current.add("dependency");
  const makeHandle = (pluginId: string, dependencies: { pluginId: string; version: string }[] = []) => ({ pluginId, manifest: { pluginId, version: "1.0.0", apps: [], dependencies }, dispose: vi.fn(async () => {}) });
  const rootHandle = makeHandle("root", [{ pluginId: "dependency", version: "=1.0.0" }]), dependency = makeHandle("dependency");
  moduleState.candidates.set("root", rootHandle); moduleState.candidates.set("dependency", dependency);
  const source = { id: "dev", list: vi.fn(async () => []), acquireModule: vi.fn(async () => ({ moduleUrl: "module", rebuiltAt: 1 })) };
  const options = { ...view.options, loadedPluginsRef: { current: [] }, registry: [{ pluginId: "root", moduleUrl: "root" }, { pluginId: "dependency", moduleUrl: "dependency" }], hubPluginSource: null, pluginSource: source, pluginInstallAbortsRef: { current: new Map() }, notePluginInstallProgress: vi.fn(), establishPrimaryWithShardRetry: vi.fn(), appId: undefined, pluginStatusById: {}, pluginInstallProgressById: {}, extensionRegistry: [] };
  const hook = renderHook(() => usePluginInstallCallbacks(options as unknown as Parameters<typeof usePluginInstallCallbacks>[0]));
  let outcome: unknown; await act(async () => { outcome = await hook.result.current.installPlugin("root"); });
  expect(outcome).toBe("failed"); expect(source.acquireModule).toHaveBeenCalledTimes(1);
  await act(async () => { outcome = await hook.result.current.installPlugin("root", undefined, undefined, { selectedPluginIds: new Set(["root"]) }); });
  expect(outcome).toBe("failed"); expect(view.options.suppressedPluginIdsRef.current.has("dependency")).toBe(true);
  await act(async () => { outcome = await hook.result.current.installPlugin("root", undefined, undefined, { selectedPluginIds: new Set(["root", "dependency"]) }); });
  expect(outcome).toBe("loaded"); expect(options.loadedPluginsRef.current).toHaveLength(2); expect(view.options.suppressedPluginIdsRef.current.has("dependency")).toBe(false);
});
it("retains explicit suppression until each requested candidate is published", async () => {
  const view = setup(); view.options.suppressedPluginIdsRef.current = new Set(["root", "dependency"]);
  const makeHandle = (pluginId: string, dependencies: { pluginId: string; version: string }[] = []) => ({ pluginId, manifest: { pluginId, version: "1.0.0", apps: [], dependencies }, dispose: vi.fn(async () => {}) });
  moduleState.candidates.set("root", makeHandle("root", [{ pluginId: "dependency", version: "=1.0.0" }]));
  moduleState.candidates.set("dependency", makeHandle("dependency"));
  let release!: () => void;
  const held = new Promise<void>(resolve => { release = resolve; });
  const source = { id: "dev", list: vi.fn(async () => []), acquireModule: vi.fn(async (id: string) => { if (id === "dependency") { await held; throw new Error("unavailable"); } return { moduleUrl: id, rebuiltAt: 1 }; }) };
  const options = { ...view.options, loadedPluginsRef: { current: [] }, registry: [{ pluginId: "root" }, { pluginId: "dependency" }], hubPluginSource: null, pluginSource: source, pluginInstallAbortsRef: { current: new Map() }, notePluginInstallProgress: vi.fn(), establishPrimaryWithShardRetry: vi.fn(), appId: undefined, pluginStatusById: {}, pluginInstallProgressById: {}, extensionRegistry: [] };
  const hook = renderHook(() => usePluginInstallCallbacks(options as unknown as Parameters<typeof usePluginInstallCallbacks>[0]));
  let pending!: Promise<unknown>;
  await act(async () => { pending = hook.result.current.installPlugin("root", undefined, undefined, { selectedPluginIds: new Set(["root", "dependency"]) }); await Promise.resolve(); });
  expect([...view.options.suppressedPluginIdsRef.current].sort()).toEqual(["dependency", "root"]);
  await act(async () => { release(); expect(await pending).toBe("failed"); });
  expect([...view.options.suppressedPluginIdsRef.current].sort()).toEqual(["dependency", "root"]);
  expect(options.loadedPluginsRef.current).toHaveLength(0);
});
function switchHook(view: ReturnType<typeof setup>) {
  const options = { ...view.options, admitProgramRetirementRef: view.options.core.admitProgramRetirementRef, hostApp: {}, session: view.host, loadedPlugins: view.loadedPluginsRef.current, setSurfaceSwitchBusy: vi.fn(), sessionSwitchGateRef: { current: createSessionAppSwitchGateV1() }, sessionWorkRef: { current: { pending: () => 0, outstanding: () => "" } }, sealedInstancesRef: { current: createSealedInstanceLedgerV1() }, retireSessionInstance: vi.fn(), appLabelsOverlay: { modeLabels: {}, windowKindLabels: {} }, uiTerminology: "default", uiLocale: "en", extraWindowCounterRef: { current: 0 }, landingAppId: "home", openInstanceIdRef: { current: null }, rememberOpenSpaceId: vi.fn(), refreshUi: vi.fn(async () => {}), showTransientNoticeRef: { current: vi.fn() }, documentServices: [], documentServiceInventoryRef: { current: [] } };
  return renderHook(() => useSwitchPluginAppState(options as unknown as Parameters<typeof useSwitchPluginAppState>[0]));
}
it("ordinary app switch Keep creates and retires nothing", async () => {
  const view = setup(); view.admit.mockResolvedValue(null as never); const hook = switchHook(view);
  let answer: unknown; await act(async () => { answer = await hook.result.current.switchToPluginApp("stdio", "after"); });
  expect(answer).toBeNull(); expect(view.handle.createApp).not.toHaveBeenCalled(); expect(view.retire).not.toHaveBeenCalled(); expect(view.sessionRef.current).toBe(view.host);
});
it("ordinary app switch starts admitted retirement before publishing its successor", async () => {
  const view = setup(), hook = switchHook(view);
  await act(async () => { await hook.result.current.switchToPluginApp("stdio", "after"); });
  expect(view.retire).toHaveBeenCalledTimes(1); expect(view.events.indexOf("retire")).toBeLessThan(view.events.indexOf("SET_SESSION")); expect(view.sessionRef.current?.app.id).toBe("after"); expect(view.release).toHaveBeenCalledTimes(1);
});

it("a stale retirement lease cannot publish a prepared Raster document", async () => {
  const view = setup(), hook = switchHook(view);
  const onPublished = vi.fn();
  view.retire.mockImplementation(async () => { view.events.push("retire-refused"); return false; });
  await act(async () => {
    await hook.result.current.adoptPreparedPrimarySession("before", {
      handle: view.handle, instanceId: 12, current: () => true,
      retirement: { signal: new AbortController().signal, persist: async () => {} }, onPublished,
    } as never);
  });
  expect(view.retire).toHaveBeenCalledExactlyOnceWith(expect.any(Function));
  expect(onPublished).not.toHaveBeenCalled();
  expect(view.sessionRef.current).toBe(view.host);
  expect(view.events).not.toContain("SET_SESSION");
  expect(view.handle.destroyApp).not.toHaveBeenCalled();
  expect(view.release).toHaveBeenCalledOnce();
});

it("a refused retirement releases the new ordinary app instance before returning", async () => {
  const view = setup(), hook = switchHook(view);
  view.retire.mockResolvedValue(false);
  let answer: unknown;
  await act(async () => { answer = await hook.result.current.switchToPluginApp("stdio", "after"); });
  expect(answer).toBeNull();
  expect(view.sessionRef.current).toBe(view.host);
  expect(view.handle.destroyApp).toHaveBeenCalledExactlyOnceWith(8);
  expect(view.release).toHaveBeenCalledOnce();
});

it("a prepared Raster switch publishes within its lease while retirement cleanup continues", async () => {
  const view = setup(), hook = switchHook(view);
  const cleanup = Promise.withResolvers<boolean>();
  const onPublished = vi.fn();
  view.retire.mockImplementation(async (commit?: () => void) => {
    view.events.push("retire-commit");
    commit?.();
    return cleanup.promise;
  });
  try {
    let switching!: Promise<void>;
    await act(async () => {
      switching = hook.result.current.adoptPreparedPrimarySession("before", {
        handle: view.handle, instanceId: 12, current: () => true,
        retirement: { signal: new AbortController().signal, persist: async () => {} }, onPublished,
      } as never);
    });
    const checkpoint = new Promise<"pending">(resolve => setTimeout(() => resolve("pending"), 0));
    expect(await Promise.race([switching, checkpoint])).toBeUndefined();
    expect(view.retire).toHaveBeenCalledExactlyOnceWith(expect.any(Function));
    expect(view.sessionRef.current?.instanceId).toBe(12);
    expect(onPublished).toHaveBeenCalledOnce();
    expect(view.events.indexOf("retire-commit")).toBeLessThan(view.events.indexOf("SET_SESSION"));
  } finally { cleanup.resolve(true); }
});
