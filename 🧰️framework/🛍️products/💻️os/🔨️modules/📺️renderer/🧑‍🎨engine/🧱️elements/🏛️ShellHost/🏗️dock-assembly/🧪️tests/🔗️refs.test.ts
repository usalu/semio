import { expect, test, vi } from "vitest";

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
  hooks.model.mockReturnValue({ focusedProgram, spawnedAppsRef, spawnedIdsRef, spawnedWorkspacesRef, mountedWindowIdsRef });
  hooks.panel.mockReturnValue({ panelActivePaths: {} });
  useDockAssembly({ extraWindowInstancesRef } as never);
  expect(Object.keys(hooks.panel.mock.calls[0]![0] as object).filter((key) => key.endsWith("Ref"))).toEqual([]);
  expect(hooks.tool).toHaveBeenCalledWith(expect.objectContaining({ focusedProgram, spawnedAppsRef, spawnedIdsRef, spawnedWorkspacesRef, mountedWindowIdsRef, extraWindowInstancesRef }));
});
