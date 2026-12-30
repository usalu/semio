import { JSDOM } from "jsdom";
import assert from "node:assert/strict";
import { mock } from "bun:test";
const dom = new JSDOM("<!doctype html><html><body></body></html>", { url: "http://localhost" });
Object.assign(globalThis, { window: dom.window, document: dom.window.document, navigator: dom.window.navigator, HTMLElement: dom.window.HTMLElement, IS_REACT_ACT_ENVIRONMENT: true });
const { renderHook, act, cleanup } = await import("@testing-library/react");
const engine = new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/", import.meta.url);
const loaderUrl = new URL("🧱️elements/🔌️PluginRuntime/🧩️module-loader/🟦️.ts", engine).href;
const loader = await import(loaderUrl);
let withdrawals = 0;
mock.module(loaderUrl, () => ({
  ...loader,
  capturePreparedPluginModuleBatchV1: (candidates: unknown[], predecessors: unknown[], owners: unknown[]) => ({
    publish: () => { assert.deepEqual(candidates, []); assert.deepEqual(predecessors, []); assert.deepEqual(owners, [handle]); withdrawals++; },
  }),
}));
const { usePluginReloadCallbacks } = await import(new URL("🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/🔄️reload-and-extension-callbacks/🟦️.ts", engine).href);
const { PluginOperationSetV1 } = await import(new URL("🧱️elements/🏛️ShellHost/🧵️backbone-worker/🔧️plugin-install-state/🔀️operations/🟦️.ts", engine).href);
let retireCalls = 0, disposed = 0, allowed = true, release!: () => void, entered!: () => void, stalled = true, flipOnRetire = false;
let wait = new Promise<void>(resolve => { release = resolve; }), started = new Promise<void>(resolve => { entered = resolve; });
const manifest = { pluginId: "video", version: "1.0.0", apps: [], dependencies: [] };
const handle = { pluginId: "video", manifest, dispose: async () => { disposed++; } };
const loaded = { current: [{ handle, manifest }] }, suppression = { current: new Set<string>() }, dispatched: any[] = [];
const core = { scope: { storage: new Map() }, openDocumentSessionsRef: { current: new Map() }, directoryHomeOpeningRef: { current: Promise.resolve() }, sealedInstancesRef: { current: { forget: () => {} } }, persistProgramDocumentRef: { current: async () => {} }, admitProgramRetirementRef: { current: async (owners: any[], current: () => boolean) => {
  assert.equal(owners.length, 0); if (stalled) { entered(); await wait; } if (!current()) return null;
  return { current, release: () => {}, retire: async () => { if (!current()) return false; retireCalls++; if (flipOnRetire) allowed = false; return true; } };
} } };
const options = { pluginOpInFlightRef: { current: new PluginOperationSetV1() }, loadedPluginsRef: loaded, installPlugin: async () => "failed", dispatch: (action: any) => dispatched.push(action), pluginSource: { id: "dev" }, sessionRef: { current: null }, directoryHomeOwnerRef: { current: null }, backboneWorkerRef: { current: null }, retireDirectoryHomeOwner: async () => {}, core, contributorInstancesRef: { current: new Map() }, hostMode: false, suppressedPluginIdsRef: suppression, pluginModuleUrlByIdRef: { current: new Map() }, recordPluginArtifactRebuiltAt: () => {}, establishPrimarySession: async () => {}, primaryPluginId: "host", pluginArtifactRebuiltAtRef: { current: new Map() }, catalog: { extensions: [] }, uiLocaleRef: { current: "en" }, uiTerminologyRef: { current: "default" }, extraWindowInstancesRef: { current: [] } };
const hook = renderHook(() => usePluginReloadCallbacks(options as never));
let operation!: Promise<void>;
await act(async () => { operation = hook.result.current.uninstallPlugin("video", new AbortController().signal, "source", () => allowed); await started; });
await act(async () => { allowed = false; release(); await operation; });
assert.equal(retireCalls, 0); assert.equal(disposed, 0); assert.equal(loaded.current.length, 1); assert.equal(suppression.current.size, 0);
stalled = false; allowed = true; flipOnRetire = true;
await act(async () => { await hook.result.current.uninstallPlugin("video", new AbortController().signal, "source", () => allowed); });
assert.equal(retireCalls, 1); assert.equal(disposed, 0); assert.equal(loaded.current.length, 1);
allowed = true; flipOnRetire = false;
await act(async () => { await hook.result.current.uninstallPlugin("video", new AbortController().signal, "source", () => allowed); });
assert.equal(retireCalls, 2); assert.equal(disposed, 1); assert.equal(loaded.current.length, 0); assert.equal(suppression.current.size, 0); assert.equal(dispatched.filter(action => action.type === "REMOVE_LOADED_PLUGIN").length, 1);
loaded.current=[{handle,manifest}];allowed=true;stalled=true;
wait=new Promise<void>(resolve=>{release=resolve});started=new Promise<void>(resolve=>{entered=resolve});
await act(async()=>{operation=hook.result.current.uninstallPlugin("video",new AbortController().signal,"group",()=>allowed);await started;});
await act(async()=>{allowed=false;release();await operation;});
assert.equal(disposed,1);assert.equal(loaded.current.length,1);assert.equal(suppression.current.size,0);assert.equal(withdrawals,0);
stalled=false;allowed=true;
await act(async()=>{await hook.result.current.uninstallPlugin("video",new AbortController().signal,"group",()=>allowed);});
assert.equal(disposed,2);assert.equal(loaded.current.length,0);assert.equal(suppression.current.has("video"),true);assert.equal(withdrawals,1);
hook.unmount(); cleanup(); console.log("Passed source uninstall admission and post-retirement guard races");
