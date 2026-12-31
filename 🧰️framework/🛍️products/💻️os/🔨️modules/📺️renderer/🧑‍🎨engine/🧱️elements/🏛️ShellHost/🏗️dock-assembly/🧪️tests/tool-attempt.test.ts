import { act, renderHook } from "@testing-library/react";
import type { ActionDescriptor } from "@semio-tech/framework";
import { ANCHORS } from "@semio-tech/ui-react";
import { StrictMode } from "react";
import { expect, it, vi } from "vitest";
import type { InputOutcomeV1 } from "../../🎯️input-ledger/🟦️.ts";
import { useToolTabSelectionEffects } from "../🪟️panel-reveal-and-tool-tabs/🟦️.ts";
import fixture from "./tool-attempts.json";

type Props = { owner: number; active: string | null; path: string[]; left: string[]; generation: number };
const { branch, custom, first, second } = fixture;
const brush = [branch, first.tab];
const fill = [branch, second.tab];
const underCustom = [custom, second.tab];
const initial: Props = { owner: 1, active: first.id, path: brush, left: [], generation: 1 };
const refused = fixture.refusal as InputOutcomeV1;
const applied = fixture.applied as InputOutcomeV1;

function mountDock(initialProps = initial, moved = false, strict = false) {
  const dispatch = vi.fn();
  const completion: Array<(outcome: InputOutcomeV1) => void> = [];
  const onActionStable = vi.fn((_action: ActionDescriptor) => new Promise<InputOutcomeV1>(resolve => completion.push(resolve)));
  const category = { id: branch, kind: "branch", children: (moved ? [first] : [first, second]).map(tool => ({ id: tool.tab, kind: "leaf" })) };
  const left = { id: custom, kind: "branch", children: [{ id: second.tab, kind: "leaf" }] };
  const dock = { anchors: Object.fromEntries(ANCHORS.map(anchor => [anchor, anchor === "bottom-middle" ? [category] : moved && anchor === "left-middle" ? [left] : []])) };
  const state = {
    scope: { rootRef: { current: null } }, focusedApp: { id: "draw", controllerId: "draw" }, dock,
    panels: {}, dispatch, onActionStable, activeWindowId: null, mobile: false,
    agentArtifactRouteRef: { current: null }, agentDeferredPlansRef: { current: new Map() },
    sessionRef: { current: null }, spawnedIdsRef: { current: [] }, leftoverInspectionIdsRef: { current: [] }, leftoverInspectionEpoch: 0,
  };
  const view = renderHook(({ owner, active, path, left, generation }: Props) => {
    useToolTabSelectionEffects({
      ...state, focusedProgram: { pluginId: "draw", appId: "draw", instanceId: owner, spawnedId: null },
      activeToolId: active, panelActivePaths: { "bottom-middle": path, "left-middle": left }, toolGeneration: () => generation,
    } as never);
  }, { initialProps, wrapper: strict ? StrictMode : undefined });
  return { ...view, completion, dispatch, onActionStable };
}

it.each([refused, fixture.superseded as InputOutcomeV1])("projects the committed tool after a $kind press", async outcome => {
  const view = mountDock();
  view.rerender({ ...initial, path: fill });
  expect(view.onActionStable).toHaveBeenCalledTimes(1);
  expect(view.dispatch).not.toHaveBeenCalled();
  await act(async () => { view.completion[0]!(outcome); });
  expect(view.dispatch.mock.calls).toEqual([[{ type: "SET_PANEL_PATH", anchor: "bottom-middle", value: brush }]]);
  expect(view.onActionStable).toHaveBeenCalledTimes(1);
});

it("restores a moved Tool leaf after a refused clear", async () => {
  const active = { ...initial, active: second.id, path: [], left: underCustom };
  const view = mountDock(active, true);
  view.rerender({ ...active, left: [custom] });
  expect(view.onActionStable).toHaveBeenCalledWith(expect.objectContaining({ args: { toolId: "", expectedGeneration: 1 } }));
  await act(async () => { view.completion[0]!(refused); });
  expect(view.dispatch.mock.calls).toEqual([[{ type: "SET_PANEL_PATH", anchor: "left-middle", value: underCustom }]]);
});

it("does not settle a new app's pending press using the previous app's result", async () => {
  const view = mountDock();
  view.rerender({ ...initial, path: fill });
  const newApp = { ...initial, owner: 2, generation: 7 };
  view.rerender(newApp);
  view.rerender({ ...newApp, path: fill });
  expect(view.onActionStable.mock.calls.map(([action]) => action)).toEqual([
    expect.objectContaining({ targetProgram: expect.objectContaining({ instanceId: 1 }), args: { toolId: second.id, expectedGeneration: 1 } }),
    expect.objectContaining({ targetProgram: expect.objectContaining({ instanceId: 2 }), args: { toolId: second.id, expectedGeneration: 7 } }),
  ]);
  view.dispatch.mockClear();
  await act(async () => { view.completion[0]!(refused); });
  expect(view.dispatch).not.toHaveBeenCalled();
  await act(async () => { view.completion[1]!(refused); });
  expect(view.dispatch.mock.calls).toEqual([[{ type: "SET_PANEL_PATH", anchor: "bottom-middle", value: brush }]]);
});

it("recognizes an accepted press without interrupting subsequent browsing", async () => {
  const view = mountDock();
  view.rerender({ ...initial, path: fill });
  view.rerender({ ...initial, path: ["command"] });
  view.rerender({ ...initial, active: second.id, path: ["command"], generation: 2 });
  await act(async () => { view.completion[0]!(applied); });
  expect(view.dispatch).not.toHaveBeenCalled();
});

it("reconciles an advanced register even before the action receipt arrives", async () => {
  const view = mountDock();
  view.rerender({ ...initial, path: fill });
  view.rerender({ ...initial, path: fill, generation: 3 });
  expect(view.dispatch.mock.calls).toEqual([[{ type: "SET_PANEL_PATH", anchor: "bottom-middle", value: brush }]]);
  view.dispatch.mockClear();
  await act(async () => { view.completion[0]!(refused); });
  expect(view.dispatch).not.toHaveBeenCalled();
  expect(view.onActionStable).toHaveBeenCalledTimes(1);
});

it("keeps the first pending activation through an effect replay", async () => {
  const view = mountDock({ ...initial, active: null, path: fill }, false, true);
  expect(view.onActionStable).toHaveBeenCalledTimes(1);
  expect(view.dispatch).not.toHaveBeenCalled();
  await act(async () => { view.completion[0]!(refused); });
  expect(view.dispatch.mock.calls).toEqual([[{ type: "SET_PANEL_PATH", anchor: "bottom-middle", value: [branch] }]]);
});
