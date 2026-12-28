import { renderHook } from "@testing-library/react";
import { expect, it, vi } from "vitest";
import { useFocusAndInput } from "../🟦️.tsx";
import { createToolRegistersV1 } from "../../🎯️input-ledger/🟦️.ts";
import { focusedProgramKeyV1, programInputsV1 } from "../../🪟️spawned-program/🟦️.ts";
import law from "./utility-scope.json";

const { focused, write } = vi.hoisted(() => ({ focused: vi.fn(), write: vi.fn() }));
vi.mock("../🎯️focused-program-and-introduction/🟦️.tsx", () => ({ useFocusedProgramAndIntroductionState: focused }));
vi.mock("../⌨️registers-and-context-menu/🟦️.tsx", () => ({
  useUtilityAndToolRegisters: () => ({ writeUtilityRegister: write }),
  useBrowserActorViewAndContextMenu: () => ({}),
}));

for (const spawnedId of [null, "guest"]) it(`keeps utility groups local and the tool shared in ${spawnedId ?? "primary"}`, () => {
  const prefix = spawnedId ? spawnedId + "::" : "";
  const owner = { pluginId: "p", appId: "editor", instanceId: 7, spawnedId };
  const windows = law.windows.map(window => ({ ...window, id: prefix + window.id }));
  const held: Record<string, string | null> = {};
  const tool = { current: null as string | null };
  const tools = createToolRegistersV1();
  const cell = tools.forApp(focusedProgramKeyV1(owner));
  const other = { ...owner, instanceId: 8 };
  tools.forApp(focusedProgramKeyV1(other)).write("inspect", null);
  const state = {
    focusedApp: { ...law, id: owner.appId }, focusedSpawnedId: spawnedId, session: { instanceId: owner.instanceId },
    focusedWindowInstancesRef: { current: windows }, focusedModeId: "edit", activeToolIdRef: tool, activeUtilityByWindowIdRef: { current: held },
  };
  focused.mockReturnValue(state);
  write.mockReset().mockImplementation((id: string, value: string | null) => { held[id] = value; });
  const core = { refreshUiRef: { current: vi.fn(async () => {}) } };
  const hook = renderHook(() => useFocusAndInput(core as never));
  try {
    for (const step of law.steps) {
      state.focusedModeId = step.mode;
      tool.current = step.mode === "paint" ? "paintStroke" : null;
      for (const [id, value] of Object.entries(step.set)) held[prefix + id] = value ?? null;
      cell.write(tool.current, null);
      hook.rerender();
      expect(tools.read(focusedProgramKeyV1(other))).toBe("inspect");
      expect(windows.map(window => held[window.id]), step.mode).toEqual(step.held);
      for (const [index, window] of law.windows.entries()) {
        const input = programInputsV1(owner, law.windows, tools, held, window.id);
        expect(input.activeToolId).toBe(tool.current ?? undefined);
        expect(input.activeUtilityId).toBe(step.held[index] ?? undefined);
      }
    }
    expect(write).toHaveBeenCalledTimes(windows.length);
  } finally { hook.unmount(); }
});
