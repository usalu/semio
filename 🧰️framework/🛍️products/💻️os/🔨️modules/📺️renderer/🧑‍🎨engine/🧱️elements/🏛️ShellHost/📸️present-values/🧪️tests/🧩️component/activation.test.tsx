/** 🧰️ A delayed app control must never act on the next focused editor. */
import { renderHook } from "@testing-library/react";
import { expect, it, vi } from "vitest";
import { resolveDispatchTarget } from "../../../🖱️shell-actions/🧭️input-funnel/🎯️dispatch-target-and-view-state/🟦️.ts";
import { useCommandState } from "../../../🔎️command-bar/🔸️command/🟦️.tsx";
import owners from "./owners.json";
import trace from "./activation.json";

const app = {
  id: "edit", controllerId: "draw", role: "editor",
  tools: [{ id: "brush", label: "Brush", iconId: "paintbrush" }],
  modes: [{ id: "edit", tools: ["brush"] }],
};
const address = { owner: { app: { pluginId: "draw", appId: app.id } }, commandId: "resize" };
const definition = { id: "resize", category: "document", inPalette: true, label: "Resize", kind: "mutation", args: [{ id: "width", label: "Width", schema: { kind: "number" }, default: 16 }] };
const change = { controllerId: "draw", action: "setBrush" };
type Leaf = { trees: [{ tree: { resolveTree(): { sections: [{ items: [{ control: { key: string; props: { onAction(action: typeof change): void } } }]; actions: [{ onClick(): void }, { onClick(): void }] }] } } }] };
const section = (tab: unknown) => (tab as Leaf).trees[0].tree.resolveTree().sections[0];

it("keeps live actions across window focus and expires commands, resets and measures across activations", () => {
  const dispatch = vi.fn();
  const submit = vi.fn(async () => ({ kind: "applied" }));
  const recordEvent = vi.fn();
  const inputs = {
    scope: { rootRef: { current: null } }, focusedApp: app, focusedModeId: "edit",
    commandCategoryList: [{ id: "document", label: "Document" }],
    resolvedCommands: [{ address, definition }],
    toolMeasuresByToolIdRef: { current: { brush: [{ kind: "toggle", id: "stroke", label: "Stroke", onChange: change }] } },
    expandedCommandIdRef: { current: null }, commandStagedArgsByCommandIdRef: { current: {} },
    replayShellOwnedCommandRef: { current: null }, dispatch, onActionStable: submit,
    tutorialRecordingRef: { current: true }, tutorialDrivenRef: { current: { active: false } }, tutorialRecorderRef: { current: { recordEvent } },
    uiLocale: "en", uiTerminology: "native", directBrowserActorForSession: () => null,
    historyStore: { get: () => ({}) },
  };
  const view = renderHook(({ owner, window, mode }) => {
    const program = owners.spawned[owner]!;
    const session = { ...program, app, viewState: { windowId: window } };
    return useCommandState({ ...inputs, session, focusedModeId: mode, focusedProgram: { ...program, spawnedId: program.id }, resolveSyncTargetSession: () => session } as never);
  }, { initialProps: { owner: 0, window: "main", mode: "edit" } });
  const first = view.result.current;
  const form = section(first.commandCategoryTabs[0]);
  const measure = section(first.toolTabs[0]).items[0].control.props;
  for (const step of trace) {
    view.rerender(step);
    dispatch.mockClear();
    submit.mockClear();
    recordEvent.mockClear();
    form.actions[0].onClick();
    form.actions[1].onClick();
    measure.onAction(change);
    expect.soft(submit.mock.calls.length, step.name).toBe(Number(step.command) + Number(step.tool));
    expect.soft(recordEvent.mock.calls.length, step.name).toBe(Number(step.command));
    expect.soft(dispatch.mock.calls.length, step.name).toBe(Number(step.command));
    expect.soft(section(view.result.current.commandCategoryTabs[0]).items[0].control.key === form.items[0].control.key).toBe(step.owner === 0);
  }
  const live = view.result.current;
  submit.mockClear();
  live.onCommand({ ...address, commandId: "undeclared" });
  expect(submit).not.toHaveBeenCalled();
  live.onCommand(address);
  expect(submit).toHaveBeenCalledOnce();
  view.unmount();
  live.onCommand(address);
  expect(submit).toHaveBeenCalledOnce();
});


it("routes a windowless app command to the focused sibling program", () => {
  const focused = owners.spawned[1]!;
  const primary = { pluginId: "host", instanceId: 1, app: { id: "home", controllerId: "host" }, viewState: {} };
  const target = { pluginId: focused.pluginId, instanceId: focused.instanceId, app, viewState: {} };
  const ports = { hostMode: true, panel: { spawnedApps: owners.spawned }, loadedPlugins: [{ handle: { pluginId: "draw" }, manifest: { apps: [app] } }], activeWindowIdRef: { current: null }, spawnedIdsRef: { current: owners.spawned.map(row => row.id) }, contributorInstancesRef: { current: new Map() }, session: primary };
  const routed: number[] = [];
  const submit = vi.fn(async (action: Parameters<typeof resolveDispatchTarget>[0]["action"]) => {
    routed.push(resolveDispatchTarget({ ...ports, action } as never).targetSession.instanceId);
    return { kind: "applied" };
  });
  const view = renderHook(() => useCommandState({
    scope: { rootRef: { current: null } }, focusedApp: app, focusedModeId: "edit", focusedProgram: { ...focused, spawnedId: focused.id },
    session: primary, resolveSyncTargetSession: () => target, resolvedCommands: [{ address, definition }], commandCategoryList: [],
    toolMeasuresByToolIdRef: { current: {} }, expandedCommandIdRef: { current: null }, commandStagedArgsByCommandIdRef: { current: {} },
    replayShellOwnedCommandRef: { current: null }, dispatch: vi.fn(), onActionStable: submit, tutorialRecordingRef: { current: false },
    tutorialDrivenRef: { current: { active: false } }, uiLocale: "en", uiTerminology: "native", directBrowserActorForSession: () => null,
    historyStore: { get: () => ({}) },
  } as never));
  view.result.current.onCommand(address);
  expect(routed).toEqual([focused.instanceId]);
});
