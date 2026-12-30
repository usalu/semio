// @vitest-environment jsdom
import { act, cleanup, renderHook } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { useEffectiveModeLayoutState } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📋️panel-hosting/🟢️effective-mode-layout/🟦️.tsx";
import { buildDispatchViewState } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🎯️dispatch-target-and-view-state/🟦️.ts";
import { selectRecentWindowIdV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🕹️shell-store/🎯️window-focus/🟦️.ts";

afterEach(cleanup);

it("a same-turn sheet dispatch cannot borrow a closed sole plan", () => {
  const plan = { kind: "window", windowKindId: "plan" }, sheet = { kind: "window", windowKindId: "sheet" };
  const both = { kind: "stack", children: [plan, sheet] }, onlySheet = { kind: "stack", children: [sheet] };
  const mounted = { current: new Set<string>() }, owners = { current: new Map<string, symbol>() }, effective = { current: null };
  const ports = { shellLayout: both, session: null, extraWindowInstances: [], appLabelsOverlay: {}, effectiveModeLayoutRef: effective, mountedWindowIdsRef: mounted, mountedWindowOwnersRef: owners, sessionRef: { current: null }, unmountedSkippedWindowBodiesRef: { current: new Map() }, spawnedWorkspacesRef: { current: null }, dispatch: vi.fn(), noteShellCommand: vi.fn() } as unknown as Parameters<typeof useEffectiveModeLayoutState>[0];
  const { result } = renderHook(() => useEffectiveModeLayoutState(ports));
  const oldPlan = owners.current.get("plan");
  expect(mounted.current.has("plan")).toBe(true);
  act(() => {
    result.current.handleModeLayoutChange(onlySheet as never);
    const args = { extraWindowInstancesRef: { current: [] }, applyLeftoverInteractionView: () => {}, uiLocale: "en", uiTerminology: "native", identityRef: { current: null }, activeUtilityByWindowIdRef: { current: {} }, activeWindowIdRef: { current: "sheet" }, mountedWindowIds: mounted.current, hostWindowId: "sheet", targetSpawnedId: null, targetSession: { app: { windowKinds: [{ id: "plan", bodyKey: "plan" }, { id: "sheet", bodyKey: "sheet" }] }, viewState: {} }, action: { action: "place" }, spawnedWindows: null } as unknown as Parameters<typeof buildDispatchViewState>[0];
    const projection = buildDispatchViewState(args);
    expect(projection.baseDispatchViewState.windowInstances?.map(row => row.id)).toEqual(["sheet"]);
    expect(selectRecentWindowIdV1(["plan"], projection.baseDispatchViewState.windowInstances ?? [], "plan")).toBeNull();
    expect(owners.current.has("plan")).toBe(false);
    result.current.handleModeLayoutChange(both as never);
    expect(owners.current.get("plan")).toBeDefined();
    expect(owners.current.get("plan")).not.toBe(oldPlan);
  });
});

it("spawned layout publishes mounts only after workspace replacement succeeds", () => {
  const plan = { kind: "window", windowKindId: "plan", instanceId: "child::plan" }, sheet = { kind: "window", windowKindId: "sheet", instanceId: "child::sheet" };
  const both = { kind: "stack", children: [plan, sheet] }, onlySheet = { kind: "stack", children: [sheet] };
  const mounted = { current: new Set<string>() }, owners = { current: new Map<string, symbol>() }, effective = { current: null };
  let refuse = true;
  const replace = vi.fn(() => { expect(mounted.current.has("child::plan")).toBe(true); if (refuse) throw Error("stale workspace"); });
  const workspace = { generation: 1, layout: both, activeWindowId: "sheet", nextWindowOrdinal: 1 };
  const ports = { shellLayout: both, session: null, extraWindowInstances: [], appLabelsOverlay: {}, effectiveModeLayoutRef: effective, mountedWindowIdsRef: mounted, mountedWindowOwnersRef: owners, sessionRef: { current: null }, unmountedSkippedWindowBodiesRef: { current: new Map() }, activeSpawnedEntry: { id: "child" }, activeSpawnedApp: { windowKinds: [{ id: "plan", bodyKey: "plan" }, { id: "sheet", bodyKey: "sheet" }] }, spawnedWorkspacesRef: { current: { read: () => workspace, replace } }, dispatch: vi.fn(), noteShellCommand: vi.fn() } as unknown as Parameters<typeof useEffectiveModeLayoutState>[0];
  const { result } = renderHook(() => useEffectiveModeLayoutState(ports));
  act(() => {
    expect(() => result.current.handleModeLayoutChange(onlySheet as never)).toThrow("stale workspace");
    expect(mounted.current.has("child::plan")).toBe(true);
    expect(ports.dispatch).not.toHaveBeenCalled();
    refuse = false;
    result.current.handleModeLayoutChange(onlySheet as never);
    expect(mounted.current.has("child::plan")).toBe(false);
    expect(owners.current.has("child::plan")).toBe(false);
    expect(ports.dispatch).toHaveBeenCalledOnce();
  });
});
