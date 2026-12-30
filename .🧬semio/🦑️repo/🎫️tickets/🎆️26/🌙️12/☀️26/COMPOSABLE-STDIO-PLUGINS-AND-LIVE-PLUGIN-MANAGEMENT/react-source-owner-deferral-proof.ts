import assert from "node:assert/strict";
import cases from "./react-source-owner-deferral.cases.json";
const expected = (name: string) => cases.find(row => row.name === name)!.expected;
import { JSDOM } from "jsdom";
import { Database } from "bun:sqlite";
const dom = new JSDOM("<!doctype html><html><body></body></html>", { url: "http://localhost" });
Object.assign(globalThis, { window: dom.window, document: dom.window.document, navigator: dom.window.navigator, HTMLElement: dom.window.HTMLElement, IS_REACT_ACT_ENVIRONMENT: true });
const React = await import("react");
const { renderHook, act, cleanup } = await import("@testing-library/react");
const engine = new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/", import.meta.url);
const source = await Bun.file(new URL("🧱️elements/🏛️ShellHost/🎮️focus-and-input/⌨️registers-and-context-menu/🟦️.tsx", engine)).text();
const start = source.lastIndexOf("  useEffect(() => {", source.indexOf("const registryIds = new Set"));
const end = source.indexOf("\n\n  useEffect(() => { sourceWorkWakeRef.current()", start);
assert(start >= 0 && end > start);
const names = ["useEffect", "registry", "extensionRegistry", "pluginInstallConcurrency", "suppressedPluginIdsRef", "loadedPluginsRef", "pluginArtifactRebuiltAtRef", "pluginModuleUrlByIdRef", "pluginAvailabilityRouteV1", "reloadPlugin", "installPlugin", "uninstallPlugin", "pluginSource", "pluginSourceActionsV1", "pluginOpInFlightRef", "sameGroupSourceUrlV1", "sessionRef", "sourceWorkWakeRef", "sourcePrimaryPluginIdRef", "captureProgramRetirementOwnersV1", "hasRequiredPluginDependent", "localPluginDependencyNodes", "pluginHandleHasActiveWorkV1", "onPluginHandleWorkIdleV1", "sourceInputsRef"];
const activate = new Function(...names, new Bun.Transpiler({ loader: "ts" }).transformSync(source.slice(start, end)));
const { pluginSourceActionsV1 } = await import(new URL("🧱️elements/🛠️ShellHelpers/🧩️extension-lifecycle/🟦️.ts", engine).href);
const { sameGroupSourceUrlV1 } = await import(new URL("🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/group-entries.ts", engine).href);
const { captureProgramRetirementOwnersV1 } = await import(new URL("🧱️elements/🏛️ShellHost/🚪️program-retirement/🟦️.ts", engine).href);
const { hasRequiredPluginDependent, localPluginDependencyNodes } = await import(new URL("🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/candidate-dependencies.ts", engine).href);
const { PluginOperationSetV1 } = await import(new URL("🧱️elements/🏛️ShellHost/🧵️backbone-worker/🔧️plugin-install-state/🔀️operations/🟦️.ts", engine).href);
const db = new Database(":memory:");
db.exec("CREATE TABLE events(seq INTEGER PRIMARY KEY, version INTEGER NOT NULL)");
const route = (loaded: boolean, old: number | undefined, next: number | undefined) => !loaded ? "install" : next === undefined || old !== undefined && next <= old ? "drop" : "hot-swap";
const handle = { pluginId: "video" };
const video = { handle, manifest: { pluginId: "video", version: "1.0.0", apps: [{ id: "viewer" }], dependencies: [] } };
const dependent = { handle: { pluginId: "client" }, manifest: { pluginId: "client", version: "1.0.0", apps: [], dependencies: [{ pluginId: "video" }] } };
const owner = { pluginId: "video", instanceId: 1, app: { id: "viewer" }, viewState: {} };
const flush = () => new Promise(resolve => setTimeout(resolve, 0));
function setup(initialSession: any, initialLoaded: any[], overrideReload?: (_id: string, revision: number, signal: AbortSignal, intent: { isSelectionCurrent(): boolean }) => Promise<string>, overrideUninstall?: (_id: string, signal: AbortSignal, origin: string, current: () => boolean) => Promise<void>) {
  const loaded = { current: initialLoaded }, sessionRef = { current: initialSession }, stamps = { current: new Map([["video", 1]]) }, urls = { current: new Map([["video", "/v1"]]) };
  const calls: string[] = [], idle = new Set<() => void>(); let busy = false; let receive!: (event: object) => void;
  const source = { async list() { return []; }, subscribe(listener: (event: object) => void) { receive = listener; return () => {}; } };
  const extensions: any[] = [], suppressed = { current: new Set<string>() }, ops = { current: new PluginOperationSetV1() };
  const reload = overrideReload ?? (async (_id: string, revision: number) => { calls.push(`reload:${revision}`); stamps.current.set("video", revision); return "installed"; });
  const install = async () => { calls.push("install"); return "installed"; };
  const uninstall = overrideUninstall ?? (async () => { calls.push("remove"); loaded.current = loaded.current.filter(entry => entry.handle.pluginId !== "video"); });
  const idleSubscribe = (_handle: unknown, callback: () => void) => { idle.add(callback); return () => idle.delete(callback); };
  const hook = renderHook(({ session, programs }: any) => {
    sessionRef.current = session; loaded.current = programs;
    const registry = [{ pluginId: "video" }];
    const wake = React.useRef<() => void>(() => {}), primary = React.useRef("host");
    const inputs = React.useRef({ registry, extensionRegistry: extensions, pluginOpInFlightRef: ops, suppressedPluginIdsRef: suppressed, loadedPluginsRef: loaded, sessionRef, pluginModuleUrlByIdRef: urls, pluginArtifactRebuiltAtRef: stamps, installPlugin: install, reloadPlugin: reload, uninstallPlugin: uninstall });
    inputs.current = { registry, extensionRegistry: extensions, pluginOpInFlightRef: ops, suppressedPluginIdsRef: suppressed, loadedPluginsRef: loaded, sessionRef, pluginModuleUrlByIdRef: urls, pluginArtifactRebuiltAtRef: stamps, installPlugin: install, reloadPlugin: reload, uninstallPlugin: uninstall };
    activate(React.useEffect, registry, extensions, () => 1, suppressed, loaded, stamps, urls, route, reload, install, uninstall, source, pluginSourceActionsV1, ops, sameGroupSourceUrlV1, sessionRef, wake, primary, captureProgramRetirementOwnersV1, hasRequiredPluginDependent, localPluginDependencyNodes, () => busy, idleSubscribe, inputs);
    React.useEffect(() => { wake.current(); }, [session, programs]);
  }, { initialProps: { session: initialSession, programs: initialLoaded } });
  return { hook, calls, idle, receive: (event: object) => receive(event), setBusy: (value: boolean) => { busy = value; }, loaded };
}
{
  const v = setup(owner, [video]);
  await act(async () => { v.receive({ kind: "built", pluginId: "video", rebuiltAt: 2, moduleUrl: "/v2" }); v.receive({ kind: "built", pluginId: "video", rebuiltAt: 3, moduleUrl: "/v3" }); await flush(); });
  assert.deepEqual(v.calls, []);
  db.exec("DELETE FROM events"); db.prepare("INSERT INTO events(version) VALUES (?)").run(2); db.prepare("INSERT INTO events(version) VALUES (?)").run(3);
  await act(async () => { v.hook.rerender({ session: null, programs: [video] }); await flush(); });
  assert.deepEqual(v.calls, [`reload:${(db.query("SELECT max(version) AS version FROM events").get() as any).version}`]);
  assert.deepEqual(v.calls, expected("active supersession")); v.hook.unmount();
}
{
  const v = setup(null, [video, dependent]);
  await act(async () => { v.receive({ kind: "removed", pluginId: "video" }); await flush(); });
  assert.deepEqual(v.calls, []);
  await act(async () => { v.hook.rerender({ session: null, programs: [video] }); await flush(); });
  assert.deepEqual(v.calls, expected("dependent release")); v.hook.unmount();
}
{
  const v = setup(null, [video]); v.setBusy(true);
  await act(async () => { v.receive({ kind: "built", pluginId: "video", rebuiltAt: 2 }); await flush(); });
  assert.deepEqual(v.calls, []); assert.equal(v.idle.size, 1);
  await act(async () => { v.setBusy(false); for (const wake of [...v.idle]) wake(); await flush(); });
  assert.deepEqual(v.calls, expected("invocation idle")); assert.equal(v.idle.size, 0); v.hook.unmount();
}
{
  const v = setup(null, [video]); v.setBusy(true);
  await act(async () => { v.receive({ kind: "built", pluginId: "video", rebuiltAt: 2 }); await flush(); });
  assert.equal(v.idle.size, 1); v.hook.unmount(); assert.equal(v.idle.size, 0);
}
{
  const host = { handle: { pluginId: "host" }, manifest: { pluginId: "host", version: "1.0.0", apps: [{ id: "studio" }], dependencies: [] } };
  const panel = JSON.stringify({ activePanelTab: "plugins", spawnedApps: [{ id: "spawned", pluginId: "video", instanceId: 7, appId: "viewer", label: "Viewer", breadcrumb: [] }] });
  const session = { pluginId: "host", instanceId: 2, app: { id: "studio" }, viewState: { panelJson: panel } };
  const v = setup(session, [host, video]);
  await act(async () => { v.receive({ kind: "built", pluginId: "video", rebuiltAt: 2 }); await flush(); });
  assert.deepEqual(v.calls, []);
  await act(async () => { v.hook.rerender({ session: { ...session, viewState: { panelJson: JSON.stringify({ activePanelTab: "plugins", spawnedApps: [] }) } }, programs: [host, video] }); await flush(); });
  assert.deepEqual(v.calls, expected("spawned owner release")); v.hook.unmount();
}
{
  let release!: () => void, entered!: () => void;
  const held = new Promise<void>(resolve => { release = resolve; }), started = new Promise<void>(resolve => { entered = resolve; });
  const calls: string[] = []; let attempt = 0;
  const v = setup(null, [video], async (_id, revision, signal, intent) => {
    calls.push(`prepare:${revision}`);
    if (++attempt === 1) { entered(); await held; }
    if (!signal.aborted && intent.isSelectionCurrent()) calls.push(`commit:${revision}`);
    return "cancelled";
  });
  await act(async () => { v.receive({ kind: "built", pluginId: "video", rebuiltAt: 2 }); await started; });
  await act(async () => { v.hook.rerender({ session: owner, programs: [video] }); });
  await act(async () => { release(); await flush(); });
  assert.deepEqual(calls, ["prepare:2"]);
  await act(async () => { v.hook.rerender({ session: null, programs: [video] }); await flush(); });
  assert.deepEqual(calls, expected("late owner arrival")); v.hook.unmount();
}
{
  const calls: string[] = []; let attempt = 0; let v: ReturnType<typeof setup>;
  v = setup(null, [video], async (_id, revision, _signal, intent) => {
    calls.push(`attempt:${revision}`);
    if (++attempt === 1) { v.setBusy(true); assert.equal(intent.isSelectionCurrent(), false); v.setBusy(false); return "refused"; }
    assert.equal(intent.isSelectionCurrent(), true); calls.push(`commit:${revision}`); return "loaded";
  });
  await act(async () => { v.receive({ kind: "built", pluginId: "video", rebuiltAt: 2 }); await flush(); await flush(); });
  assert.deepEqual(calls, expected("transient reload activity")); assert.equal(v.idle.size, 0); v.hook.unmount();
}
{
  const calls: string[] = []; let attempt = 0; let v: ReturnType<typeof setup>;
  v = setup(null, [video], undefined, async (_id, _signal, _origin, current) => {
    calls.push("attempt");
    if (++attempt === 1) { v.setBusy(true); assert.equal(current(), false); v.setBusy(false); return; }
    assert.equal(current(), true); calls.push("remove"); v.loaded.current = [];
  });
  await act(async () => { v.receive({ kind: "removed", pluginId: "video" }); await flush(); await flush(); });
  assert.deepEqual(calls, expected("transient uninstall activity")); assert.equal(v.idle.size, 0); v.hook.unmount();
}
cleanup(); db.close(); console.log("Passed React source owner, dependent, idle, supersession and cleanup cases");
