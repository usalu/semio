import { act, renderHook } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { presentValueFormsV1, presentValueRequestV1, presentValuesStateV1, useSeededStagedArgsV1, type PresentValueSourceV1 } from "../../🟦️.ts";
import { formSourceResolverV1 } from "../../🪟️sources/🟦️.ts";
import { commandDraftsForSessionV1, switchCommandDraftsV1 } from "../../../../🐚️Shell/🕹️shell-store/📝️command-drafts/🟦️.ts";
import type { CommandPanelState } from "../../../../🐚️Shell/🗃️state-shapes/🟦️.ts";
import { useCommandOwnerV1 } from "../../../🔎️command-bar/🔸️command/🪪️owner/🟦️.ts";
import cases from "./owners.json";

const source = (width: number): PresentValueSourceV1 => ({
  owner: String(width),
  describe: async () => ({ mutations: [{ id: "resize", valueSources: { width: "/width" } }] }),
  read: async () => ({ width }),
});

describe("editor form ownership", () => {
  it("retires command and tool callbacks when switching away and back", () => {
    const [one, other] = cases.spawned;
    const view = renderHook(({ owner }) => useCommandOwnerV1(owner, "draw"), { initialProps: { owner: one! } });
    const first = view.result.current;
    for (const row of cases.targets) expect(first({ pluginId: row.pluginId, instanceId: row.instanceId, app: { id: row.appId } })).toBe(row.accept);
    view.rerender({ owner: other! });
    expect(first()).toBe(false);
    view.rerender({ owner: one! });
    expect(first()).toBe(false);
    const last = view.result.current;
    expect(last()).toBe(true);
    view.unmount();
    expect(last()).toBe(false);
  });

  it("uses the active program for commands and each window for actions", async () => {
    const registry = presentValueFormsV1({});
    const resolver = formSourceResolverV1(source(cases.primary.width), new Map(cases.spawned.map(row => [row.id, source(row.width)])), "one");
    const view = renderHook(() => ({
      command: useSeededStagedArgsV1("command", {}, registry, resolver),
      pane: useSeededStagedArgsV1("pane", {}, registry, resolver),
    }));
    await act(async () => {
      for (const row of cases.forms) registry.show(row.kind as "command" | "pane", row.key, "resize", row.windowId);
    });
    for (const row of cases.forms) expect(view.result.current[row.kind as "command" | "pane"][row.key]?.width ?? null).toBe(row.width);
    view.unmount();
  });

  it("drops a stale schema before reading a retired document", async () => {
    let finish!: (value: unknown) => void;
    let reads = 0;
    const slow = { ...source(1), describe: () => new Promise<unknown>(resolve => { finish = resolve; }), read: async () => { reads++; return {}; } };
    const registry = presentValueFormsV1({});
    registry.show("command", "resize", "resize");
    const view = renderHook(({ current }) => useSeededStagedArgsV1("command", {}, registry, () => current), { initialProps: { current: slow as PresentValueSourceV1 } });
    expect(presentValuesStateV1(view.result.current.resize)).toBe("pending");
    await act(async () => { view.rerender({ current: source(2) }); });
    await act(async () => { finish(await source(1).describe()); });
    expect(reads).toBe(0);
    expect(view.result.current.resize?.width).toBe(2);
    view.unmount();
  });

  it("keeps typed arguments and default acceptance local to one opening", async () => {
    const registry = presentValueFormsV1({});
    let close = registry.show("command", "resize", "resize");
    const pending = { ...source(1), describe: () => new Promise<unknown>(() => {}) };
    const view = renderHook(({ owner }) => useSeededStagedArgsV1("command", { resize: { height: 7 } }, registry, () => owner), { initialProps: { owner: pending as PresentValueSourceV1 } });
    const first = presentValueRequestV1(view.result.current.resize)!;
    act(() => registry.declare({ ...first, state: "unanswered" }));
    expect(presentValuesStateV1(view.result.current.resize)).toBe(undefined);
    await act(async () => { view.rerender({ owner: source(2) }); });
    expect(view.result.current.resize?.width).toBe(2);
    expect(view.result.current.resize?.height).toBe(7);
    await act(async () => {
      close();
      close = registry.show("command", "resize", "resize");
      view.rerender({ owner: source(3) });
    });
    expect(view.result.current.resize?.width).toBe(3);
    act(() => close());
    view.unmount();
  });

  it("switches drafts with the real panel carriage and discards a replaced instance", () => {
    const session = (activeSpawnedId: string, instanceId: number) => ({
      ...cases.primary,
      app: { id: cases.primary.appId },
      viewState: { panelJson: JSON.stringify({
        activePanelTab: "work",
        activeSpawnedId,
        spawnedApps: cases.spawned.map(({ id, pluginId, appId, instanceId: own }) => ({ id, pluginId, appId, instanceId: id === "one" ? instanceId : own, label: appId, breadcrumb: [] })),
      }) },
    }) as unknown as NonNullable<Parameters<typeof commandDraftsForSessionV1>[1]>;
    const one = session("one", 2);
    const other = session("other", 2);
    const key = "app:draw:edit:resize";
    const original = { expandedCommandId: key, stagedArgsByCommandId: { [key]: { width: 73 } } };
    expect(commandDraftsForSessionV1(original, one, one, false)).toBe(original);
    const switched = commandDraftsForSessionV1(original, one, other, false);
    expect(switched.stagedArgsByCommandId[key]).toBe(undefined);
    expect(commandDraftsForSessionV1(switched, other, one, false).stagedArgsByCommandId[key]?.width).toBe(73);
    const replaced = commandDraftsForSessionV1(switched, other, session("one", 4), false);
    expect(replaced.stagedArgsByCommandId[key]).toBe(undefined);
    expect(Object.keys(replaced.inactive ?? {}).length).toBe(0);
  });

  it("parks typed commands by instance, preserves OS drafts and drops closed owners", () => {
    const key = "app:draw:edit:resize";
    let state: CommandPanelState = { expandedCommandId: null, stagedArgsByCommandId: { "os:preferences": { scale: 2 } } };
    let previous = "root";
    for (const step of cases.next) {
      const live = new Set(["root", ...cases.spawned.map(row => row.id).filter(id => id !== step.retire)]);
      state = switchCommandDraftsV1(state, previous, step.active, live);
      if (step.typed !== undefined) state = { ...state, expandedCommandId: key, stagedArgsByCommandId: { ...state.stagedArgsByCommandId, [key]: { width: step.typed } } };
      expect(state.stagedArgsByCommandId[key]?.width).toBe(step.typed ?? step.expected);
      expect(state.expandedCommandId).toBe(step.typed || step.expected ? key : null);
      expect(state.stagedArgsByCommandId["os:preferences"]?.scale).toBe(2);
      previous = step.active;
    }
  });
});
