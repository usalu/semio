// @vitest-environment jsdom
import { act, cleanup, renderHook } from "@testing-library/react";
import { useReducer, useRef } from "react";
import { afterEach, expect, it, vi } from "vitest";
import { useEffectiveModeLayoutState } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📋️panel-hosting/🟢️effective-mode-layout/🟦️.tsx";
import { shellLayoutReducer } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/♻️slice-reducers/🟦️.ts";
import { selectRecentWindowIdV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🕹️shell-store/🎯️window-focus/🟦️.ts";
import type { ShellLayoutState } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🗃️state-shapes/🟦️.ts";

afterEach(cleanup);

it("does not revive a closed plan's focus after same-turn reopening without focus", () => {
  const planA = { kind: "window", windowKindId: "plan", instanceId: "plan-a" }, planB = { kind: "window", windowKindId: "plan", instanceId: "plan-b" }, sheet = { kind: "window", windowKindId: "sheet" };
  const both = { kind: "stack", children: [planA, planB, sheet] }, withoutA = { kind: "stack", children: [planB, sheet] };
  const initial = { activeWindowId: "sheet", recentWindowIds: ["sheet", "plan-a", "plan-b"], shellLayout: both, extraWindowInstances: [], windowTitlesById: {}, windowIconsById: {}, panels: {}, dockOverride: null, panelPathMemory: {}, treeOpenStates: {}, activeExampleId: "", mobilePanelPath: [], mobilePanelVisible: false } as unknown as ShellLayoutState;
  const mounted = { current: new Set<string>() }, owners = { current: new Map<string, symbol>() }, effective = { current: null };
  const { result } = renderHook(() => {
    const [state, dispatch] = useReducer(shellLayoutReducer, initial);
    const rendered = useRef(state); rendered.current = state;
    const ports = { shellLayout: state.shellLayout, session: null, extraWindowInstances: [], appLabelsOverlay: {}, effectiveModeLayoutRef: effective, mountedWindowIdsRef: mounted, mountedWindowOwnersRef: owners, sessionRef: { current: null }, unmountedSkippedWindowBodiesRef: { current: new Map() }, spawnedWorkspacesRef: { current: null }, dispatch, noteShellCommand: vi.fn() } as unknown as Parameters<typeof useEffectiveModeLayoutState>[0];
    const layout = useEffectiveModeLayoutState(ports);
    return { dispatch, rendered, layout };
  });
  act(() => {
    result.current.dispatch({ type: "WINDOWS_RETIRED", windowIds: ["plan-a"], programIds: [] });
    result.current.layout.handleModeLayoutChange(withoutA as never);
    result.current.layout.handleModeLayoutChange(both as never);
    const roster = [{ id: "plan-a", windowKindId: "plan" }, { id: "plan-b", windowKindId: "plan" }, { id: "sheet", windowKindId: "sheet" }].filter(row => mounted.current.has(row.id));
    expect(selectRecentWindowIdV1(result.current.rendered.current.recentWindowIds, roster, "plan")).toBe("plan-b");
  });
});
