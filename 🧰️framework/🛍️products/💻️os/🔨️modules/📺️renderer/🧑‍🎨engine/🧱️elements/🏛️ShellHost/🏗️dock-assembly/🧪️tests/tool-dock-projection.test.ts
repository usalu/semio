import { renderHook } from "@testing-library/react";
import { ANCHORS } from "@semio-tech/ui-react";
import { expect, it, vi } from "vitest";
import { programArmedToolRevealV1 } from "../../../🛠️ShellHelpers/🎛️command-registry/🟦️.tsx";
import { useToolTabSelectionEffects } from "../🪟️panel-reveal-and-tool-tabs/🟦️.ts";
import fixture from "./tool-dock-projection.json";

it("reveals an available newly armed tool outside its category", () => {
  for (const step of fixture.steps) {
    const active = step.available ? step.active : null;
    const inCategory = step.selected !== "command";
    expect(programArmedToolRevealV1(step.previous, active, inCategory)).toBe(step.reveal);
    if (inCategory || step.reveal) {
      expect(active === null ? fixture.branch[0] : `tool.${active}`).toBe(step.next);
    } else {
      expect(step.selected).toBe(step.next);
    }
  }
});

it.each([false, true])("shows a newly armed tool and preserves other browsing on mobile=%s", mobile => {
  const [category] = fixture.branch;
  const branch = { id: category, kind: "branch", children: [{ id: "tool.paintBrush", kind: "leaf" }] };
  const tabs = [branch, { id: "command", kind: "leaf" }];
  const dock = { anchors: Object.fromEntries(ANCHORS.map(anchor => [anchor, anchor === "bottom-middle" ? tabs : []])) };
  const dispatch = vi.fn();
  const onActionStable = vi.fn(() => new Promise(() => {}));
  const state = {
    scope: { rootRef: { current: null } }, focusedApp: { id: "draw", controllerId: "draw" }, dock,
    focusedProgram: { pluginId: "draw", appId: "draw", instanceId: 1, spawnedId: null },
    panels: {}, dispatch, onActionStable, mobile, mobilePanelTabs: tabs, toolGeneration: () => 0,
    activeWindowId: null, agentArtifactRouteRef: { current: null }, agentDeferredPlansRef: { current: new Map() },
    sessionRef: { current: null }, spawnedIdsRef: { current: [] }, leftoverInspectionIdsRef: { current: [] }, leftoverInspectionEpoch: 0,
  };
  const view = renderHook<void, { activeToolId: string | null; path: string[] }>(({ activeToolId, path }) => {
    useToolTabSelectionEffects({ ...state, activeToolId, mobilePanelPath: path, panelActivePaths: { "bottom-middle": path } } as never);
  }, { initialProps: { activeToolId: null, path: ["command"] } });
  const path = [category!, "tool.paintBrush"];
  const pathType = mobile ? "SET_MOBILE_PANEL_PATH" : "SET_PANEL_PATH";
  view.rerender({ activeToolId: "paintBrush", path: ["command"] });
  expect(dispatch).toHaveBeenCalledWith(expect.objectContaining({ type: pathType, value: path }));
  view.rerender({ activeToolId: "paintBrush", path });
  dispatch.mockClear();
  view.rerender({ activeToolId: "paintBrush", path: ["command"] });
  expect(dispatch).not.toHaveBeenCalled();
  expect(onActionStable).not.toHaveBeenCalled();
});

it.each([false, true])("preserves a tool through a mode whose Tool tabs omit it on mobile=%s", mobile => {
  const [category] = fixture.branch;
  const tabs = (offered: boolean) => [
    { id: category, kind: "branch", children: (offered ? ["paintBrush", "fill"] : ["fill"]).map(id => ({ id: `tool.${id}`, kind: "leaf" })) },
    { id: "command", kind: "leaf" },
  ];
  const dispatch = vi.fn();
  const onActionStable = vi.fn(() => new Promise(() => {}));
  const view = renderHook(({ offered, path }: { offered: boolean; path: string[] }) => {
    const nodes = tabs(offered);
    useToolTabSelectionEffects({
      scope: { rootRef: { current: null } }, focusedApp: { id: "draw", controllerId: "draw" },
      focusedProgram: { pluginId: "draw", appId: "draw", instanceId: 1, spawnedId: null },
      dock: { anchors: Object.fromEntries(ANCHORS.map(anchor => [anchor, anchor === "bottom-middle" ? nodes : []])) },
      panels: {}, dispatch, onActionStable, mobile, mobilePanelTabs: nodes, toolGeneration: () => 0,
      mobilePanelPath: path, panelActivePaths: { "bottom-middle": path }, activeToolId: "paintBrush", activeWindowId: null,
      agentArtifactRouteRef: { current: null }, agentDeferredPlansRef: { current: new Map() },
      sessionRef: { current: null }, spawnedIdsRef: { current: [] }, leftoverInspectionIdsRef: { current: [] }, leftoverInspectionEpoch: 0,
    } as never);
  }, { initialProps: { offered: true, path: [category!, "tool.paintBrush"] } });
  const pathType = mobile ? "SET_MOBILE_PANEL_PATH" : "SET_PANEL_PATH";
  dispatch.mockClear();
  view.rerender({ offered: false, path: [category!] });
  expect(onActionStable).not.toHaveBeenCalled();
  expect(dispatch).not.toHaveBeenCalled();
  view.rerender({ offered: false, path: ["command"] });
  expect(dispatch).not.toHaveBeenCalled();
  view.rerender({ offered: true, path: ["command"] });
  expect(dispatch).toHaveBeenCalledWith(expect.objectContaining({ type: pathType, value: [category, "tool.paintBrush"] }));
  expect(onActionStable).not.toHaveBeenCalled();
});

it("follows a Tool leaf that has been moved to another anchor", () => {
  const [category] = fixture.branch;
  const { toolId, source, target, parent, leaf } = fixture.moved;
  const dispatch = vi.fn();
  const onActionStable = vi.fn(() => new Promise(() => {}));
  const branch = { id: category, kind: "branch", children: [{ id: "tool.paintBrush", kind: "leaf" }] };
  const left = { id: parent[0], kind: "branch", children: [{ id: `tool.${toolId}`, kind: "leaf" }] };
  const dock = { anchors: Object.fromEntries(ANCHORS.map(anchor => [anchor, anchor === source ? [branch] : anchor === target ? [left] : []])) };
  const primary = [category!, "tool.paintBrush"];
  const view = renderHook<void, { activeToolId: string | null; toolPath: string[]; leftPath: string[] }>(({ activeToolId, toolPath, leftPath }) => {
    useToolTabSelectionEffects({
      scope: { rootRef: { current: null } }, focusedApp: { id: "draw", controllerId: "draw" },
      focusedProgram: { pluginId: "draw", appId: "draw", instanceId: 1, spawnedId: null }, dock, panels: {}, dispatch, onActionStable,
      mobile: false, panelActivePaths: { [source]: toolPath, [target]: leftPath }, activeToolId, activeWindowId: null,
      toolGeneration: () => 0, agentArtifactRouteRef: { current: null }, agentDeferredPlansRef: { current: new Map() },
      sessionRef: { current: null }, spawnedIdsRef: { current: [] }, leftoverInspectionIdsRef: { current: [] }, leftoverInspectionEpoch: 0,
    } as never);
  }, { initialProps: { activeToolId: "paintBrush", toolPath: primary, leftPath: parent } });
  view.rerender({ activeToolId: "paintBrush", toolPath: primary, leftPath: leaf });
  expect(onActionStable).toHaveBeenLastCalledWith(expect.objectContaining({ args: { toolId, expectedGeneration: 0 } }));
  view.rerender({ activeToolId: toolId, toolPath: primary, leftPath: leaf });
  expect(dispatch).toHaveBeenCalledWith({ type: "SET_PANEL_PATH", anchor: source, value: [category] });
  dispatch.mockClear();
  view.rerender({ activeToolId: null, toolPath: [category!], leftPath: leaf });
  expect(dispatch).toHaveBeenCalledWith({ type: "SET_PANEL_PATH", anchor: target, value: parent });
  expect(onActionStable).toHaveBeenCalledTimes(1);
});
