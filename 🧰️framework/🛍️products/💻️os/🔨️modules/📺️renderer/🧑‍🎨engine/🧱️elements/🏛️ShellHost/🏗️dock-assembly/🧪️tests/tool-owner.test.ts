/** 🧰️ A retained Tool tab path follows the focused app register across activations. */
import { renderHook, waitFor } from "@testing-library/react";
import { expect, test, vi } from "vitest";
import { SET_ACTIVE_TOOL_ACTION_ID } from "@semio-tech/framework";
import { ANCHORS } from "@semio-tech/ui-react";
import { FRAMEWORK_CATEGORY_TOOL_ID } from "../../../🛠️ShellHelpers/🔩️plumbing/🟦️.ts";
import { useToolTabSelectionEffects } from "../🪟️panel-reveal-and-tool-tabs/🟦️.ts";
import { useDocumentServicesState } from "../../🛫️spawned-session/🔶️document-services/🟦️.ts";
import { spawnedWindowInstanceIdV1 } from "../../🪟️spawned-program/🟦️.ts";
import focus from "./tool-focus.json";
import trace from "./tool-owner.json";

const ref = <T>(current: T) => ({ current });

test("an inherited selection follows the new program even while the old program has a pending activation", () => {
  const dispatch = vi.fn();
  const onActionStable = vi.fn<Parameters<typeof useToolTabSelectionEffects>[0]["onActionStable"]>(() => new Promise(() => {}));
  const focusedApp = { id: "edit", controllerId: "draw" };
  const branch = { kind: "branch", id: FRAMEWORK_CATEGORY_TOOL_ID, children: ["brush", "fill"].map(id => ({ kind: "leaf", id: `tool.${id}` })) };
  const dock = { anchors: Object.fromEntries(ANCHORS.map(anchor => [anchor, anchor === "bottom-middle" ? [branch] : []])) };
  const state = {
    scope: { rootRef: ref(null) }, focusedApp, dock, panels: {}, dispatch, onActionStable,
    agentArtifactRouteRef: ref(null), agentDeferredPlansRef: ref(new Map()), sessionRef: ref(null), spawnedIdsRef: ref([]),
    leftoverInspectionIdsRef: ref([]), leftoverInspectionEpoch: 0, activeWindowId: null,
    mobile: false, toolGeneration: () => 0,
  };
  const path = (tool: string | null) => tool === null ? [branch.id] : [branch.id, `tool.${tool}`];
  const view = renderHook<void, { owner: number; active: string | null; selected: string | null }>(({ owner, active, selected }) => {
    useToolTabSelectionEffects({
      ...state, focusedProgram: { pluginId: "draw", appId: "edit", instanceId: owner, spawnedId: null }, activeToolId: active,
      panelActivePaths: { "bottom-middle": path(selected) },
    } as never);
  }, { initialProps: { owner: 0, active: null, selected: "brush" } });
  for (const [index, { owner, active, selected, outcome, tool }] of trace.entries()) {
    if (index > 0) view.rerender({ owner, active, selected });
    expect.soft(onActionStable.mock.calls.map(([action]) => [action.action, action.args]), String(index)).toEqual(outcome === "activate" ? [[SET_ACTIVE_TOOL_ACTION_ID, { toolId: tool ?? "", expectedGeneration: 0 }]] : []);
    expect.soft(dispatch.mock.calls.map(([event]) => [event.type, event.value]), String(index)).toEqual(outcome === "select" ? [["SET_PANEL_PATH", path(tool)]] : []);
    dispatch.mockClear();
    onActionStable.mockClear();
  }
});

test("a primary editor requests the tool section as soon as its focused pane changes", () => {
  const app = { id: "edit", controllerId: "draw", tools: focus.tools.map(id => ({ id })), panelTabs: [] };
  const session = { pluginId: "draw", instanceId: 1, app, viewState: {} };
  const refreshUi = vi.fn(async () => {});
  const state = {
    scope: { rootRef: ref(null) }, focusedApp: app, focusedProgram: { pluginId: "draw", appId: app.id, instanceId: 1, spawnedId: null },
    agentArtifactRouteRef: ref(null), agentDeferredPlansRef: ref(new Map()), sessionRef: ref(session), spawnedIdsRef: ref([]),
    leftoverInspectionIdsRef: ref([]), leftoverInspectionEpoch: 0, dock: { anchors: Object.fromEntries(ANCHORS.map(anchor => [anchor, []])) },
    panelActivePaths: {},
    refreshUi,
  };
  const view = renderHook(activeWindowId => useToolTabSelectionEffects({ ...state, activeWindowId } as never), {
    initialProps: focus.windows[0]!,
  });
  view.rerender(focus.windows[1]!);
  expect(refreshUi.mock.calls).toEqual(focus.windows.map(() => [session, { kind: "partial", panelBodies: focus.panelBodies, tools: true }]));
});

test("focus within a spawned editor refreshes its own guest view with the exact addressed pane", async () => {
  const spawned = { id: "draw-2", pluginId: "draw", appId: "edit", instanceId: 2 };
  const app = { id: "edit", modes: [{ id: "edit" }], panelTabs: [] };
  const workspace = { generation: 1, windows: focus.windows.map(id => ({ id, windowKindId: "canvas", bodyKey: id })), activeModeId: "edit" };
  const hostWindow = (id: string) => spawnedWindowInstanceIdV1(spawned.id, id);
  const loadedPlugins = [{ handle: { pluginId: "draw" }, manifest: { apps: [app] } }];
  const activeWindowIdRef = ref(hostWindow(focus.windows[0]!));
  const publishContributions = vi.fn(async (_: { viewState: Record<string, unknown> }) => ({ status: "retired" }));
  const state = {
    hostMode: true, session: { pluginId: "host", instanceId: 1, app: { id: "home" }, viewState: {} },
    panel: { spawnedApps: [spawned], activeSpawnedId: spawned.id }, focusedSpawnedId: spawned.id, focusedProgram: { ...spawned, spawnedId: spawned.id },
    shellLayout: { kind: "stack", children: focus.windows.map(id => ({ kind: "window", windowKindId: "canvas", instanceId: hostWindow(id) })) },
    activeWindowIdRef, loadedPluginsRef: ref(loadedPlugins), spawnedIdsRef: ref([spawned.id]), sessionRef: ref(null),
    spawnedRefreshSlotsRef: ref(new Map()), spawnedRefreshLedgerRef: ref({ enter: () => new Map(), current: () => true }),
    spawnedWorkspacesRef: ref({ read: () => workspace }), treeWindowSchedulerRef: ref({ viewStateFields: () => ({}) }),
    activeUtilityByWindowIdRef: ref(Object.fromEntries(focus.expected.map(row => [hostWindow(row.windowId), row.activeUtilityId]))),
    toolRegisters: { read: () => focus.tools[0] ?? null }, publishContributions,
  };
  const view = renderHook(id => {
    const activeWindowId = hostWindow(id);
    activeWindowIdRef.current = activeWindowId;
    useDocumentServicesState({ core: { ...state, activeWindowId } as never });
  }, { initialProps: focus.windows[0]! });
  await waitFor(() => expect(publishContributions).toHaveBeenCalledTimes(1));
  view.rerender(focus.windows[1]!);
  await waitFor(() => expect(publishContributions).toHaveBeenCalledTimes(2));
  expect(publishContributions.mock.calls.map(([request]) => request.viewState)).toMatchObject(focus.expected);
});
