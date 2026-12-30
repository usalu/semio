import { expect, test } from "bun:test";
import { shellLayoutReducer } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/♻️slice-reducers/🟦️.ts";
import { recentWindowIdsV1, selectRecentWindowIdV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🕹️shell-store/🎯️window-focus/🟦️.ts";
import type { ShellLayoutState } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🗃️state-shapes/🟦️.ts";
import vectors from "./bim-plan-window-focus.vectors.json" with { type: "json" };
import { buildDispatchViewState } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🎯️dispatch-target-and-view-state/🟦️.ts";
import { initialShellState, shellReducer } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🕹️shell-store/🟦️.ts";

const state = (): ShellLayoutState => ({ activeWindowId: null, recentWindowIds: [], extraWindowInstances: [], windowTitlesById: {}, windowIconsById: {}, panels: {}, shellLayout: null, dockOverride: null, panelPathMemory: {}, treeOpenStates: {}, activeExampleId: "", mobilePanelPath: [], mobilePanelVisible: false } as unknown as ShellLayoutState);
const focus = (s: ShellLayoutState, id: string | null) => shellLayoutReducer(s, { type: "SET_ACTIVE_WINDOW_ID", value: id });

test("shell focus, retirement, restore and separate sessions", () => {
  for (const row of vectors) {
    const roster = row.windows.map(({ id, kind }) => ({ id, windowKindId: kind }));
    const selected = selectRecentWindowIdV1(row.recent, roster, row.kind);
    expect(selected, row.name).toBe(row.expected);
    expect(recentWindowIdsV1(row.recent, roster)).toEqual(row.recent.filter(id => roster.some(window => window.id === id)));
  }
  let alice = focus(focus(focus(state(), "p1"), "p2"), "sheet");
  const bob = focus(focus(state(), "p1"), "sheet");
  const roster = [{ id: "p1", windowKindId: "plan" }, { id: "p2", windowKindId: "plan" }, { id: "sheet", windowKindId: "sheet" }];
  expect(selectRecentWindowIdV1(alice.recentWindowIds, roster, "plan")).toBe("p2");
  expect(selectRecentWindowIdV1(bob.recentWindowIds, roster, "plan")).toBe("p1");
  expect(focus(alice, "sheet")).toBe(alice);
  alice = shellLayoutReducer(alice, { type: "WINDOWS_RETIRED", windowIds: ["p2"], programIds: [] });
  expect(alice.recentWindowIds).toEqual(["sheet", "p1"]);
  expect(selectRecentWindowIdV1(alice.recentWindowIds, roster.filter(w => w.id !== "p2"), "plan")).toBe("p1");
  alice = focus(alice, "p2");
  expect(alice.recentWindowIds[0]).toBe("p2");
  alice = shellLayoutReducer(alice, { type: "APPLY_TUTORIAL_UI_SNAPSHOT", snapshot: { activeWindowId: "sheet", shellLayout: null, extraWindowInstances: [], panelPatches: {}, treeOpenStates: {} } as never });
  expect(alice.recentWindowIds.slice(0, 3)).toEqual(["sheet", "p2", "p1"]);
  const removed = shellLayoutReducer(focus(focus(state(), "program::p"), "other::p"), { type: "PROGRAM_INSTANCE_REPLACED", programId: "program", replacedInstanceId: 1, liveWindowIds: ["program::p"], roster: ["program", "other"] });
  expect(removed.recentWindowIds).toEqual(["other::p"]);
  let bounded = state();
  for (let i = 0; i < 80; i++) bounded = focus(bounded, `w${i}`);
  expect(bounded.recentWindowIds).toHaveLength(80);
  expect(bounded.recentWindowIds[0]).toBe("w79");
});

test("changing primary program retires its focus without affecting spawned programs", () => {
  let shell = initialShellState({ plugins: [], locale: "en", storage: { get: () => null, set: () => {}, remove: () => {} } as never });
  const session = (id: number) => ({ pluginId: "plugin", instanceId: id, app: { id: "bim" }, viewState: {} } as never);
  shell = shellReducer(shell, { type: "SET_SESSION", value: session(1) });
  shell = shellReducer(shell, { type: "SET_ACTIVE_WINDOW_ID", value: "plan" });
  shell = shellReducer(shell, { type: "SET_ACTIVE_WINDOW_ID", value: "spawn::plan" });
  shell = shellReducer(shell, { type: "SET_SESSION", value: session(2) });
  expect(shell.layout.recentWindowIds).toEqual(["spawn::plan"]);
});

test.skip("dispatch projects history only to its mounted program and translates host IDs", () => {
  const windows = [{ id: "plan", windowKindId: "plan", bodyKey: "plan" }, { id: "sheet", windowKindId: "sheet", bodyKey: "sheet" }, { id: "closed", windowKindId: "plan", bodyKey: "plan" }];
  const args = { extraWindowInstancesRef: { current: [] }, applyLeftoverInteractionView: () => {}, uiLocale: "en", uiTerminology: "native", identityRef: { current: null }, activeUtilityByWindowIdRef: { current: {} }, activeWindowIdRef: { current: "a::sheet" }, recentWindowIds: ["b::plan", "a::sheet", "a::closed", "a::plan"], mountedWindowIds: new Set(["a::plan", "a::sheet", "b::plan"]), hostWindowId: "a::sheet", targetSpawnedId: "a", targetSession: { app: { windowKinds: [] }, viewState: {} }, action: { action: "place" }, spawnedWindows: windows } as unknown as Parameters<typeof buildDispatchViewState>[0];
  const result = buildDispatchViewState(args);
  expect(result.baseDispatchViewState.recentWindowIds).toEqual(["sheet", "plan"]);
  expect(result.baseDispatchViewState.focusedWindowId).toBe("sheet");
  expect(result.dispatchWindowId).toBe("sheet");
});
