/** 🎛️ A view change a program answers reaches its own windows and register, never the program in focus. */
import { describe, expect, it, vi } from "vitest";
import { createToolRegistersV1 } from "../../../🎯️input-ledger/🟦️.ts";
import { focusedProgramKeyV1 } from "../../../🪟️spawned-program/🟦️.ts";
import { applySetActiveToolEffect, applySetActiveUtilityEffect, applySpawnedPanelV1, effectProgramV1 } from "../🟦️.ts";

import { noteAppToolChoiceV1 } from "../../../🧰️tool-choice/🟦️.ts";
import toolAnswerOrder from "./tool-answer-order.json";

const app = { id: "draw", controllerId: "c", tools: [{ id: "shape" }], utilities: [{ id: "pen" }], windowKinds: [{ id: "page", bodyKey: "page", utilities: ["pen"] }] };
const emitter = { pluginId: "p", instanceId: 7, app, viewState: {} };
const entry = { id: "space-1", pluginId: "p", appId: "draw", instanceId: 7 };

function host(spawned: readonly (typeof entry)[]) {
  return {
    sessionRef: { current: { pluginId: "host", instanceId: 1, app: { id: "home" }, viewState: {} } },
    spawnedAppsRef: { current: spawned },
    spawnedWorkspacesRef: { current: { read: () => ({ windows: [{ id: "page", windowKindId: "page", bodyKey: "page" }] }) } },
    extraWindowInstancesRef: { current: [] },
    mountedWindowIdsRef: { current: new Set(["space-1::page"]) },
    toolRegisters: createToolRegistersV1(),
  } as unknown as Parameters<typeof effectProgramV1>[0];
}

describe("view changes of a spawned program", () => {
  it("writes the utility under the host window id and the tool into the emitter's register", () => {
    const core = host([entry]), program = effectProgramV1(core, emitter as never)!;
    const writeUtilityRegister = vi.fn(() => ({ kind: "applied" }));
    const writeToolRegister = vi.fn(() => ({ kind: "applied" }));
    const view = applySetActiveUtilityEffect({ program, writeUtilityRegister: writeUtilityRegister as never, activeWindowIdRef: { current: "home" }, effect: { setActiveUtility: { windowId: "page", utilityId: "pen" } }, nextViewState: {} as never, answeredSeq: null });
    expect(writeUtilityRegister.mock.calls).toEqual([["space-1::page", "pen", null]]);
    expect(view.activeUtilityByWindowId).toEqual({ page: "pen" });
    expect(view.activeUtilityId).toBeUndefined();
    expect(applySetActiveToolEffect({ program, writeToolRegister: writeToolRegister as never, effect: { setActiveTool: { toolId: "shape" } }, nextViewState: view, answeredSeq: null }).viewState.activeToolId).toBe("shape");
    expect(writeToolRegister.mock.calls[0]).toEqual(["shape", null, core.toolRegisters.forApp(focusedProgramKeyV1({ pluginId: "p", appId: "draw", instanceId: 7, spawnedId: "space-1" }))]);
  });

  it("refuses undeclared choices and has no emitter for a program that left", () => {
    const program = effectProgramV1(host([entry]), emitter as never)!, write = vi.fn();
    const view = {} as never;
    expect(applySetActiveUtilityEffect({ program, writeUtilityRegister: write, activeWindowIdRef: { current: "home" }, effect: { setActiveUtility: { windowId: "page", utilityId: "brush" } }, nextViewState: view, answeredSeq: null })).toBe(view);
    expect(applySetActiveToolEffect({ program, writeToolRegister: write, effect: { setActiveTool: { toolId: "brush" } }, nextViewState: view, answeredSeq: null })).toEqual({ viewState: view, changed: false });
    expect(write).not.toHaveBeenCalled();
    expect(effectProgramV1(host([]), emitter as never)).toBeUndefined();
  });

  it("hands only a changed shared panel to the primary view", () => {
    const primary = { panelJson: "a", activeToolId: "select" } as never;
    expect(applySpawnedPanelV1(primary, { panelJson: "a" } as never, { panelJson: "a", activeToolId: "shape" } as never)).toBe(primary);
    expect(applySpawnedPanelV1(primary, { panelJson: "a" } as never, { panelJson: "b", activeToolId: "shape" } as never)).toEqual({ panelJson: "b", activeToolId: "select" });
  });
});

for (const row of toolAnswerOrder) {
  it(row.name, () => {
    const core = host([entry]);
    const program = effectProgramV1(core, emitter as never)!;
    const owner = row.scope === "same" ? program.toolCell : core.toolRegisters.forApp("second-instance");
    noteAppToolChoiceV1(owner, row.choice);
    const write = vi.fn(() => ({ kind: "applied" }));
    const effect = { setActiveTool: { toolId: "shape" } };
    expect(applySetActiveToolEffect({ program, effect, nextViewState: {} as never, writeToolRegister: write as never, answeredSeq: row.answer }).changed).toBe(row.changed);
    expect(write).toHaveBeenCalledTimes(Number(row.changed));
  });
}
