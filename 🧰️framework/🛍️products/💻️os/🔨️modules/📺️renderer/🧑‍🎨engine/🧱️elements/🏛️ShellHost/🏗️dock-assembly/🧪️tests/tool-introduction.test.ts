import { renderHook } from "@testing-library/react";
import { ANCHORS } from "@semio-tech/ui-react";
import { expect, it, vi } from "vitest";
import { createToolRegistersV1 } from "../../🎯️input-ledger/🟦️.ts";
import { focusedProgramKeyV1 } from "../../🪟️spawned-program/🟦️.ts";
import { useIntroductionRevealEffects } from "../🎓️override-anchors-and-introduction/🟦️.ts";
import fixture from "./tool-attempts.json";

it("reads and writes the tutorial's exact app register while a sibling app has focus", () => {
  const toolRegisters = createToolRegistersV1();
  const owner = { pluginId: "draw", appId: "edit", instanceId: 1, spawnedId: null };
  const sibling = { ...owner, instanceId: 2, spawnedId: "detached" };
  const session = { pluginId: owner.pluginId, instanceId: owner.instanceId, app: { id: owner.appId, controllerId: "draw" } };
  const primaryTool = toolRegisters.forApp(focusedProgramKeyV1(owner));
  const siblingTool = toolRegisters.forApp(focusedProgramKeyV1(sibling));
  siblingTool.write(fixture.second.id, null);
  const onActionStable = vi.fn();
  const dispatch = vi.fn();
  const branch = { id: fixture.branch, kind: "branch", children: [] };
  const dock = { anchors: Object.fromEntries(ANCHORS.map(anchor => [anchor, anchor === "bottom-middle" ? [branch] : []])) };
  const state = {
    session, onActionStable, toolRegisters, activeToolIdRef: { current: siblingTool.read().value },
    dock, panels: {}, dispatch, mobile: false, treeOpenStates: {},
  };
  const { rerender } = renderHook(({ focusedProgram, preparing }) => {
    useIntroductionRevealEffects({
      ...state, focusedProgram,
      introductionToolId: preparing ? fixture.second.id : null,
      introductionToolPickIds: preparing ? [] : [fixture.second.id],
      activeIntroductionStep: { id: "pick-tool" },
    } as never);
  }, { initialProps: { focusedProgram: sibling as typeof owner | typeof sibling, preparing: true } });
  expect(onActionStable.mock.calls[0]?.[0]).toMatchObject({ targetProgram: owner, args: { toolId: fixture.second.id, expectedGeneration: 0 } });
  primaryTool.write(fixture.second.id, null);
  rerender({ focusedProgram: sibling, preparing: false });
  expect(onActionStable).toHaveBeenCalledTimes(1);
  expect(dispatch).not.toHaveBeenCalled();
  rerender({ focusedProgram: owner, preparing: false });
  expect(onActionStable.mock.calls[1]?.[0]).toMatchObject({ targetProgram: owner, args: { toolId: "", expectedGeneration: 1 } });
  expect(dispatch).toHaveBeenCalledWith({ type: "SET_PANEL_PATH", anchor: "bottom-middle", value: [fixture.branch] });
  expect(siblingTool.read().value).toBe(fixture.second.id);
});
