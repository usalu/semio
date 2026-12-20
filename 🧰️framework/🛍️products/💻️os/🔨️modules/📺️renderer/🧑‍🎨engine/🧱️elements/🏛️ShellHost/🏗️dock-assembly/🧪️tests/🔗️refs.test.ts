import { expect, test, vi } from "vitest";

const hooks = vi.hoisted(() => ({ model: vi.fn(), panel: vi.fn(), tool: vi.fn() }));
vi.mock("../🧱️dock-model-and-persistence/🟦️.ts", () => ({ useDockModel: hooks.model, useDockPersistence: () => ({}) }));
vi.mock("../🎓️override-anchors-and-introduction/🟦️.ts", () => ({ useOverrideAnchorsAndIntroductionIds: () => ({}), useIntroductionRevealEffects: () => {} }));
vi.mock("../🪟️panel-reveal-and-tool-tabs/🟦️.ts", () => ({ usePanelPathsAndOverrideReveals: hooks.panel, useToolTabSelectionEffects: hooks.tool }));
import { useDockAssembly } from "../🟦️.ts";

test("dock assembly passes the live window ownership refs to focus and artifact routes", () => {
  const spawnedAppsRef = { current: [] };
  const spawnedIdsRef = { current: [] };
  const spawnedWorkspacesRef = { current: {} };
  const mountedWindowIdsRef = { current: new Set(["main"]) };
  const extraWindowInstancesRef = { current: [] };
  hooks.model.mockReturnValue({ spawnedAppsRef, spawnedIdsRef, spawnedWorkspacesRef, mountedWindowIdsRef });
  hooks.panel.mockReturnValue({ panelActivePaths: {} });
  useDockAssembly({ extraWindowInstancesRef } as never);
  expect(hooks.panel).toHaveBeenCalledWith(expect.objectContaining({ spawnedAppsRef, spawnedIdsRef, spawnedWorkspacesRef, mountedWindowIdsRef }));
  expect(hooks.tool).toHaveBeenCalledWith(expect.objectContaining({ spawnedAppsRef, spawnedIdsRef, spawnedWorkspacesRef, mountedWindowIdsRef, extraWindowInstancesRef }));
});
