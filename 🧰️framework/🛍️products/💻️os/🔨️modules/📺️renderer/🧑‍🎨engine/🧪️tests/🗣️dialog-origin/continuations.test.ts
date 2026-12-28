import { expect, it, vi } from "vitest";
import { makeEffectDispatchOne } from "../../🧱️elements/🛠️ShellHelpers/🔩️plumbing/🚀️effect-dispatch/🟦️.ts";
import cases from "./continuations.json";

it.each(cases)("$name", async row => {
  const viewState = {
    locale: "en", terminology: "native", activeModeId: "edit", activeToolId: "fill",
    windowId: "main", activeWindowKindId: "canvas", activeUtilityId: "brush",
    activeUtilityByWindowId: { main: "brush", "preview-2": "pick" },
    windowInstances: [{ id: "main", windowKindId: "canvas" }, { id: "preview-2", windowKindId: "preview" }],
  };
  const app = { id: "draw", commands: [{ id: "regenerate" }], modes: [], windowKinds: [{ id: "canvas" }, { id: "preview" }] };
  const session = { pluginId: "test", app, instanceId: 7, viewState };
  const invoke = vi.fn(async (_id: number, _wire: string, _view: typeof viewState) => ({ requestedEffects: [] }));
  const command = vi.fn(invoke.getMockImplementation()!);
  const handle = { handleAction: invoke, handleCommand: row.missingPort ? undefined : command };
  const sink = vi.fn(async (_response: unknown, _target: typeof session) => {});
  const dispatch = makeEffectDispatchOne({ handle } as never, session as never, sink as never, () => true, () => viewState as never);
  await dispatch(row.action, { windowId: row.target, ...(row.kind ? { windowKindId: row.kind } : {}) });
  expect(invoke).toHaveBeenCalledTimes(Number(row.channel === "action"));
  expect(command).toHaveBeenCalledTimes(Number(row.channel === "command"));
  if (row.channel === "refuse") return expect(sink).not.toHaveBeenCalled();
  const [, wire, view] = (row.channel === "command" ? command : invoke).mock.calls[0]!;
  expect(view.windowId).toBe(row.view);
  expect(view.activeUtilityId ?? null).toBe(row.utility);
  expect(view.activeToolId).toBe("fill");
  expect(sink.mock.calls[0]?.[1].viewState).toBe(view);
  if (row.channel === "action") expect(JSON.parse(wire).address).toMatchObject({ windowInstanceId: view.windowId, windowKindId: view.activeWindowKindId });
});
