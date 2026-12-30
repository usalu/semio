import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { createShellStoreV1, initialShellState } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🕹️shell-store/🟦️.ts";

const source = readFileSync(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📐️layout-hotkeys/🔸️apply-named-layout/🟦️.ts", import.meta.url), "utf8");
const anchor = "export function useApplyNamedLayoutState(";
if (source.split(anchor).length !== 2) throw Error("The authored layout hook cannot be identified");
const hook = new Bun.Transpiler({ loader: "ts" }).transformSync(source.slice(source.indexOf(anchor) + "export ".length));
const identity = (value: unknown) => value;
const idle = () => {};
const capabilities = {
  useCallback: identity, useEffect: idle, useRef: (current: unknown) => ({ current }), useActionHotkey: idle, declaredAppFindV1: () => null,
  shellOverridesForAppV1: identity, SURFACE_ROLE_CONTROL_IDS: { editor: "editor", viewer: "viewer" },
  activeToolForModeV1: () => null, focusedProgramV1: identity, focusedProgramKeyV1: () => "bim",
  resolveLayoutForMode: (_app: unknown, mode: string) => mode,
  withLocalizedWindowKindLabels: identity,
  applyFrameworkLayoutSeed: (mode: string) => ({ modeLayout: mode, extraInstances: [{ id: mode + "-extra", windowKindId: mode }] }),
  seededActiveWindowId: identity,
};
const useApplyNamedLayoutState = new Function(...Object.keys(capabilities), hook + "\nreturn useApplyNamedLayoutState;")(...Object.values(capabilities)) as (bindings: object) => { applyModeChange(mode: string): void };

function setup() {
  const store = createShellStoreV1(initialShellState({ plugins: [], locale: "en", storage: { get: () => null, set: idle, remove: idle } as never }));
  const session = { pluginId: "bim", instanceId: 1, app: { id: "model", modes: ["edit", "ceiling", "sheet"].map(id => ({ id })), windowKinds: [] }, viewState: { activeModeId: "edit" } };
  store.dispatch({ type: "SET_SESSION", value: session as never });
  store.dispatch({ type: "SET_ACTIVE_WINDOW_ID", value: "plan" });
  const refreshes: { mode: string; currentMode: string | undefined; focus: string | null; extras: string[] }[] = [];
  const extraWindowInstancesRef = { current: [] as { id: string; windowKindId: string; title?: string }[] };
  const { applyModeChange } = useApplyNamedLayoutState({
    dispatch: store.dispatch, focusedSpawnedId: null, session,
    sessionRef: { get current() { return store.ref.current.pluginRuntime.session; } },
    extraWindowInstancesRef, extraWindowCounterRef: { current: 0 },
    core: { shellStateRef: store.ref, toolRegisters: { forApp: () => ({ read: () => ({ value: null }) }) } },
    refreshUi: async (target: typeof session, _scope: unknown, extra: { id: string }[]) => {
      const current = store.ref.current;
      refreshes.push({ mode: target.viewState.activeModeId, currentMode: current.pluginRuntime.session?.viewState.activeModeId, focus: current.layout.activeWindowId, extras: extra.map(row => row.id) });
    },
  });
  return { applyModeChange, refreshes, store, extraWindowInstancesRef };
}

test("a focused mode refresh observes the committed mode, layout focus and extra windows", async () => {
  const { applyModeChange, refreshes } = setup();
  applyModeChange("ceiling");
  await Promise.resolve();
  expect(refreshes).toEqual([{ mode: "ceiling", currentMode: "ceiling", focus: "ceiling", extras: ["ceiling-extra"] }]);
});

test("an already replaced mode or session does not start a stale mode refresh", async () => {
  const { store, applyModeChange, refreshes } = setup();
  applyModeChange("ceiling");
  applyModeChange("sheet");
  await Promise.resolve();
  expect(refreshes).toEqual([{ mode: "sheet", currentMode: "sheet", focus: "sheet", extras: ["sheet-extra"] }]);
  applyModeChange("ceiling");
  store.dispatch({ type: "SET_SESSION", value: null });
  await Promise.resolve();
  expect(refreshes).toHaveLength(1);
});

test("a new title on the current layout does not cancel its mode refresh", async () => {
  const { applyModeChange, refreshes, store, extraWindowInstancesRef } = setup();
  applyModeChange("ceiling");
  extraWindowInstancesRef.current = extraWindowInstancesRef.current.map(window => ({ ...window, title: "Reflected ceiling" }));
  store.dispatch({ type: "SET_EXTRA_WINDOW_INSTANCES", value: extraWindowInstancesRef.current });
  await Promise.resolve();
  expect(refreshes).toEqual([{ mode: "ceiling", currentMode: "ceiling", focus: "ceiling", extras: ["ceiling-extra"] }]);
});
