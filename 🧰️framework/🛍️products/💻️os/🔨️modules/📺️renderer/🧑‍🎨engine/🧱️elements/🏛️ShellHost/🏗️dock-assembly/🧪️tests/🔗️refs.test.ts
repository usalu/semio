import { expect, test, vi } from "vitest";
import { renderHook } from "@testing-library/react";
import type { ActiveSession } from "../../../🐚️Shell/📦️program-sessions/🟦️.ts";

const hooks = vi.hoisted(() => ({ model: vi.fn(), panel: vi.fn(), tool: vi.fn() }));
vi.mock("../🧱️dock-model-and-persistence/🟦️.ts", () => ({ useDockModel: hooks.model, useDockPersistence: () => ({}) }));
vi.mock("../🎓️override-anchors-and-introduction/🟦️.ts", () => ({ useOverrideAnchorsAndIntroductionIds: () => ({}), useIntroductionRevealEffects: () => {} }));
vi.mock("../🪟️panel-reveal-and-tool-tabs/🟦️.ts", () => ({ usePanelPathsAndOverrideReveals: hooks.panel, useToolTabSelectionEffects: hooks.tool }));
import { useDockAssembly } from "../🟦️.ts";

test("dock assembly passes the live window ownership refs to the artifact route, and the panel paths need none", () => {
  const spawnedAppsRef = { current: [] };
  const spawnedIdsRef = { current: [] };
  const spawnedWorkspacesRef = { current: {} };
  const mountedWindowIdsRef = { current: new Set(["main"]) };
  const extraWindowInstancesRef = { current: [] };
  const focusedProgram = { pluginId: "draw", appId: "edit", instanceId: 1, spawnedId: null };
  const model = { focusedProgram, spawnedAppsRef, spawnedIdsRef, spawnedWorkspacesRef, mountedWindowIdsRef, mobile: true,
    mobilePanelTabs: [{ kind: "leaf", id: "find", icon: () => null, name: "Find", trees: [] }],
  };
  hooks.model.mockReturnValue(model);
  hooks.panel.mockReturnValue({ panelActivePaths: {} });
  const hook = renderHook(() => useDockAssembly({ extraWindowInstancesRef } as never));
  expect(Object.keys(hooks.panel.mock.calls[0]![0] as object).filter((key) => key.endsWith("Ref"))).toEqual([]);
  expect(hooks.tool).toHaveBeenCalledWith(expect.objectContaining({ focusedProgram, spawnedAppsRef, spawnedIdsRef, spawnedWorkspacesRef, mountedWindowIdsRef, extraWindowInstancesRef }));
  const resolveTab = hook.result.current.resolvePanelTabLocation;
  const owner = { pluginId: focusedProgram.pluginId, app: { id: focusedProgram.appId }, instanceId: focusedProgram.instanceId } as ActiveSession;
  expect(resolveTab(owner, "find")).toEqual({ anchor: null, path: ["find"] });
  hooks.model.mockReturnValue({ ...model, focusedProgram: { ...focusedProgram, instanceId: 2 } });
  hook.rerender();
  expect(resolveTab(owner, "find")).toBeNull();
  expect(resolveTab({ ...owner, instanceId: 2 }, "find")).toEqual({ anchor: null, path: ["find"] });
  hook.unmount();
  expect(resolveTab({ ...owner, instanceId: 2 }, "find")).toBeNull();
});
