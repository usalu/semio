// @vitest-environment jsdom
import { act, cleanup, renderHook } from "@testing-library/react";
import { useSyncExternalStore } from "react";
import { afterEach, expect, it, vi } from "vitest";
import { createShellStoreV1, initialShellState } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🕹️shell-store/🟦️.ts";
import { selectRecentWindowIdV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🕹️shell-store/🎯️window-focus/🟦️.ts";
import { useEffectiveModeLayoutState } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📋️panel-hosting/🟢️effective-mode-layout/🟦️.tsx";

afterEach(cleanup);
const session = (id: number) => ({ pluginId: "plugin", instanceId: id, app: { id: "bim" }, viewState: {} } as never);
const make = () => createShellStoreV1(initialShellState({ plugins: [], locale: "en", storage: { get: () => null, set: () => {}, remove: () => {} } as never }));

it("keeps close, reopen and refocus authoritative before React rerenders", () => {
  const planA = { kind: "window", windowKindId: "plan", instanceId: "plan-a" }, planB = { kind: "window", windowKindId: "plan", instanceId: "plan-b" }, sheet = { kind: "window", windowKindId: "sheet" };
  const both = { kind: "stack", children: [planA, planB, sheet] }, withoutA = { kind: "stack", children: [planB, sheet] };
  const store = make();
  store.dispatch({ type: "SET_SESSION", value: session(1) });
  store.dispatch({ type: "SET_SHELL_LAYOUT", value: both as never });
  for (const id of ["inactive::plan", "plan-b", "plan-a", "sheet"]) store.dispatch({ type: "SET_ACTIVE_WINDOW_ID", value: id });
  const mounted = { current: new Set<string>() }, owners = { current: new Map<string, symbol>() }, effective = { current: null };
  const { result } = renderHook(() => {
    const state = useSyncExternalStore(store.subscribe, store.getSnapshot, store.getSnapshot);
    const ports = { shellLayout: state.layout.shellLayout, session: null, extraWindowInstances: [], appLabelsOverlay: {}, effectiveModeLayoutRef: effective, mountedWindowIdsRef: mounted, mountedWindowOwnersRef: owners, sessionRef: { current: null }, unmountedSkippedWindowBodiesRef: { current: new Map() }, spawnedWorkspacesRef: { current: null }, dispatch: store.dispatch, noteShellCommand: vi.fn() } as unknown as Parameters<typeof useEffectiveModeLayoutState>[0];
    return { state, layout: useEffectiveModeLayoutState(ports) };
  });
  const roster = () => [{ id: "plan-a", windowKindId: "plan" }, { id: "plan-b", windowKindId: "plan" }, { id: "sheet", windowKindId: "sheet" }].filter(row => mounted.current.has(row.id));
  act(() => {
    store.dispatch({ type: "WINDOWS_RETIRED", windowIds: ["plan-a"], programIds: [] });
    result.current.layout.handleModeLayoutChange(withoutA as never);
    result.current.layout.handleModeLayoutChange(both as never);
    expect(result.current.state.layout.recentWindowIds).toContain("plan-a");
    expect(selectRecentWindowIdV1(store.ref.current.layout.recentWindowIds, roster(), "plan")).toBe("plan-b");
    expect(store.ref.current.layout.recentWindowIds).toContain("inactive::plan");
    store.dispatch({ type: "SET_ACTIVE_WINDOW_ID", value: "plan-a" });
    store.dispatch({ type: "SET_ACTIVE_WINDOW_ID", value: "sheet" });
    expect(selectRecentWindowIdV1(store.ref.current.layout.recentWindowIds, roster(), "plan")).toBe("plan-a");
  });
  expect(result.current.state).toBe(store.ref.current);
});

it("reduces each action once, keeps inactive owners and respects replacement and subscriptions", () => {
  const store = make(), seen: unknown[] = [];
  const unsubscribe = store.subscribe(() => seen.push(store.getSnapshot()));
  store.dispatch({ type: "SET_SESSION", value: session(1) });
  for (const id of ["other::plan", "child::plan", "plan"]) store.dispatch({ type: "SET_ACTIVE_WINDOW_ID", value: id });
  let calls = 0;
  store.dispatch({ type: "SET_ACTIVE_WINDOW_ID", value: prior => { calls++; return prior; } });
  expect(calls).toBe(1);
  expect(seen).toHaveLength(4);
  store.dispatch({ type: "SET_SESSION", value: session(2) });
  expect(store.ref.current.layout.recentWindowIds).toEqual(["child::plan", "other::plan"]);
  store.dispatch({ type: "PROGRAM_INSTANCE_REPLACED", programId: "child", replacedInstanceId: 1, liveWindowIds: ["child::plan"], roster: ["child", "other"] });
  expect(store.ref.current.layout.recentWindowIds).toEqual(["other::plan"]);
  unsubscribe();
  const count = seen.length;
  store.dispatch({ type: "SET_ACTIVE_WINDOW_ID", value: "other::plan" });
  expect(seen).toHaveLength(count);
});
