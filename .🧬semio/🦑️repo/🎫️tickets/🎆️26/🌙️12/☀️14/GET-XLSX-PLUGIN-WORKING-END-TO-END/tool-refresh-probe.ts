/** 🛠️ Executes the real tool activation handler with a program-owned mock host. */
import assert from "node:assert/strict";
import { resolve } from "node:path";
const root = resolve(import.meta.dir, "../../../../../../..");
const module = resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🧰️utility-and-tool-activation/🟦️.ts");
assert.equal(new Bun.CryptoHasher("sha256").update(await Bun.file(module).arrayBuffer()).digest("hex"), "058621254ca93553e546bd23efb08af5da9b09a287a87ff494d84cd87ad12b88");
const { handleSetActiveToolAction } = await import(module);
for (const vector of [
  { name: "unfocused", provenance: null, captured: undefined, windows: ["main"], expected: "main" },
  { name: "addressed", provenance: "main", captured: "main", windows: ["main"], expected: "main" },
  { name: "stale", provenance: "old", captured: "old", windows: ["main"], expected: undefined },
  { name: "empty", provenance: null, captured: undefined, windows: [], expected: undefined },
] as const) {
  const calls: unknown[][] = [], refresh: unknown[][] = [];
  const app = { id: "editor", controllerId: "editor-controller", tools: [{ id: "draw" }], windowKinds: [{ id: "main", bodyKey: "board" }] };
  const session = { pluginId: "p", instanceId: 1, app, viewState: { activeModeId: "edit" } };
  const windows = vector.windows.map(id => ({ id, windowKindId: id, bodyKey: "board" }));
  const target = { session, windows, extraInstances: [], spawnedId: null, hostId: (id: string) => id, ...(vector.name === "addressed" ? { guestWindowId: "main" } : {}) };
  const result = await handleSetActiveToolAction({
    overlayRoot: {}, toolCell: { read: () => ({ value: null }) }, focused: false,
    writeToolRegister: () => ({ kind: "applied", changed: true }), completeIntroductionInteraction: () => {},
    loadedPlugins: [{ handle: { pluginId: "p", handleAction: async (...args: unknown[]) => { calls.push(args); return { historyPatch: undefined, output: null, requestedEffects: [] }; } } }],
    uiLocaleRef: { current: "en" }, uiTerminologyRef: { current: "native" }, activeUtilityByWindowIdRef: { current: {} },
    applyHistoryPatch: () => {}, applyLeftoverInteractionView: () => {}, isCurrentEffectOwner: () => true,
    applyHostEffects: async (...args: unknown[]) => { refresh.push(args); },
    action: { controllerId: "editor-controller", action: "setActiveTool", args: { toolId: "draw" }, ...(vector.captured === undefined ? {} : { shortcutWindow: { id: vector.captured } }) },
    refuse: (reason: string, detail: string) => { throw Error(reason + ": " + detail); }, target,
    entry: { provenance: { windowId: vector.provenance, inputSeq: 1 } }, primaryActionOwner: {}, applied: () => "applied",
  } as never);
  assert.equal(result, "applied", vector.name);
  assert.equal(calls.length, vector.expected ? 1 : 0, vector.name);
  assert.equal(refresh.length, vector.expected ? 1 : 0, vector.name);
  if (vector.expected) {
    assert.equal((calls[0]![2] as { windowId: string; activeToolId: string }).windowId, vector.expected);
    assert.equal((calls[0]![2] as { activeToolId: string }).activeToolId, "draw");
    assert.deepEqual(refresh[0]![2], { kind: "full" });
  }
}
console.log("4 actual tool-handler ownership and refresh cases passed");
