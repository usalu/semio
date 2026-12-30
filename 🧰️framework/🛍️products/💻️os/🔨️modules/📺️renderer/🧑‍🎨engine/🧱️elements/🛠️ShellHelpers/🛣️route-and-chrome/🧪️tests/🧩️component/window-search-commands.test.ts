/** 📚️ The palette's commands in the window search: below the tools while no tool runs, never while one does. */
import { describe, expect, it, vi } from "vitest";
import { type ActionDescriptor, type WindowEngagement } from "@semio-tech/framework";
import { createGestureSampleLaneV1, registerGestureLaneV1, runAfterGestureLanesV1 } from "../../../../🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import { toolNamesV1, otherWindowToolCommandsV1, windowEngagementToSearchSpec, windowEngagementToSpec, windowSearchCommandsV1 } from "../../🟦️.tsx";
import selectionOrder from "../🧫️fixtures/window-engagement-order.json" with { type: "json" };

import catalogue from "../🧫️fixtures/window-catalogue-input.json" with { type: "json" };
import scope from "../🧫️fixtures/window-search.json" with { type: "json" };

const gestureRoot = {};
const names = toolNamesV1([{ id: "startTool", args: [{ id: "tool", schema: { options: scope.tools } }] }], []);

const commands = windowSearchCommandsV1([
  { id: "command.group", label: "Gruppieren", menu: { shortcut: "Cmd+G" }, onSelect: vi.fn() },
  { id: "window-action.wall", ownerWindowId: "canvas", label: "Wall…", onSelect: vi.fn() },
  { id: "panel.history", label: "History", onSelect: vi.fn() },
], "canvas");
const engagement = (sessionActive: boolean) => ({ sessionActive, input: { id: "engagement-input" }, possibleEngagements: [{ id: "building.placeWall", label: "Wall", detail: "w" }] });

describe("window search commands", () => {
  it("keeps app commands and dispatches only the searching instance’s actions", () => {
    scope.windows.forEach((windowId, index) => {
      const calls: string[] = [];
      const items = scope.rows.map(row => ({ ...row, label: row.id, onSelect: () => calls.push(row.ownerWindowId ?? row.id) }));
      for (const command of windowSearchCommandsV1(items, windowId)) command.onSelect();
      expect(calls).toEqual(scope.expected[index]);
    });
  });

  it("offers peer tools without exposing another window’s live options", () => {
    const calls: string[] = [];
    const peers = scope.peers.map(({ windowId, sessionActive, id, label }) => ({
      windowId, title: windowId,
      engagement: { sessionActive, possibleEngagements: [{ id, label, action: selectionOrder.selection }] },
      run: () => calls.push(windowId),
    }));
    for (const tool of otherWindowToolCommandsV1(undefined, peers, names)) tool.onSelect();
    expect(calls).toEqual(scope.toolOwners);
  });

  it("shares only declared tools by id across windows and languages", () => {
    const run = vi.fn();
    const own = { input: { id: "find" }, possibleEngagements: [{ id: "line", label: "Line", action: selectionOrder.selection }] };
    const peers = scope.mixed.map(({ id, label }, index) => ({
      windowId: String(index), title: String(index), run,
      engagement: { possibleEngagements: [{ id, label, action: { ...selectionOrder.selection, args: { possibleId: id } } }] },
    }));
    const tools = otherWindowToolCommandsV1(own, peers, names);
    const local = ["command.save", "window-action.zoom"].map(id => ({ id, label: "Line", onSelect: vi.fn() }));
    const spec = windowEngagementToSearchSpec(gestureRoot, own, vi.fn(), [...local, ...tools]);
    expect(spec?.possibles?.map(row => row.id)).toEqual(scope.visible);
    expect(tools[0]?.words).toEqual(scope.axisWords);
    tools[0]!.onSelect();
    expect(run).toHaveBeenCalledExactlyOnceWith(peers[2]!.engagement.possibleEngagements[0]!.action);
  });

  it.each(catalogue.states)("separates catalogue commands from tool input when active is $active", state => {
    const source = (action: string) => ({ controllerId: "pane.controller", action });
    const items = windowSearchCommandsV1([...catalogue.commands, { id: "window-action.scale", ownerWindowId: "main", label: "Scale" }].map(row => ({ ...row, onSelect: vi.fn() })), "main");
    const spec = windowEngagementToSearchSpec(gestureRoot, {
      sessionActive: state.active,
      input: {
        id: "pane-engagement", value: "12", onChange: source("engagementInput"), onSubmit: source("engagementSubmit"),
        onAbort: source("engagementAbort"), onRepeatLast: source("engagementRepeatLast"),
      },
      possibleEngagements: state.entries.map(row => ({ ...row, action: source("engagementChoose") })),
    }, vi.fn(), [...items, { id: "tool.axis", label: "Axis", onSelect: vi.fn() }], names, true);
    expect(spec?.possibles?.map(row => row.id)).toEqual(state.expectedRows);
    expect(spec?.input?.value).toBe(state.active ? "12" : undefined);
    expect(Boolean(spec?.input?.onChange)).toBe(state.active);
    expect(Boolean(spec?.input?.onSubmit)).toBe(state.submit !== "none");
    expect(Boolean(spec?.input?.onAbort)).toBe(state.active);
    expect(Boolean(spec?.input?.onRepeatLast)).toBe(!state.active);
  });

  it("takes the commands and window actions of the palette", () => {
    expect(commands.map((command) => [command.id, command.keys])).toEqual([["command.group", "Cmd+G"], ["window-action.wall", undefined]]);
  });

  it("keeps separate action and tool identities with matching labels", () => {
    const spec = windowEngagementToSearchSpec(gestureRoot, engagement(false), vi.fn(), commands);
    expect(spec?.possibles?.map((row) => [row.id, row.command ?? false])).toEqual([["building.placeWall", false], ["command.group", true], ["window-action.wall", true]]);
  });

  it("offers none while a tool waits for a value or an option", () => {
    expect(windowEngagementToSearchSpec(gestureRoot, engagement(true), vi.fn(), commands)?.possibles?.map((row) => row.id)).toEqual(["building.placeWall"]);
  });
});

describe("window tool selections share the gesture lane's order", () => {
  for (const route of ["search", "compact value"] as const) {
    for (const [phase, expected] of [["active", selectionOrder.active], ["idle", selectionOrder.idle]] as const) {
      it(`keeps ${phase} ${route} selection ordered against a blocked pointer release`, async () => {
        const trace: string[] = [];
        const finishRelease = Promise.withResolvers<void>();
        const actionSent = Promise.withResolvers<ActionDescriptor>();
        let step = "previous step";
        const lane = createGestureSampleLaneV1<number, void>({ send: event => {
          if (event.phase === "begin") trace.push("press");
          if (event.phase === "end") {
            trace.push("release started");
            return finishRelease.promise.then(() => {
              step = "next step";
              trace.push("release settled");
            });
          }
        } });
        const onAction = (action: ActionDescriptor) => {
          trace.push(`action on ${step}`);
          actionSent.resolve(action);
        };
        const action = selectionOrder.selection, label = selectionOrder.label;
        const state: WindowEngagement = {
          sessionActive: phase === "active",
          input: { id: "engagement-input" },
          possibleEngagements: [{ id: "diameter", label, action }],
          options: [{ id: "diameter", label, action }],
        };
        const select = route === "search"
          ? windowEngagementToSearchSpec(gestureRoot, state, onAction)?.possibles?.[0]?.onSelect
          : windowEngagementToSpec(gestureRoot, state, onAction)?.options?.[0]?.onPress;

        registerGestureLaneV1(gestureRoot, lane as never);
        try {
          lane.begin(1, 1, undefined);
          lane.end(2, undefined);
          expect(select).toBeTypeOf("function");
          select!();
          expect(trace).toEqual(expected.whileBlocked);
          finishRelease.resolve();
          expect(await actionSent.promise).toEqual(action);
          expect(trace).toEqual(expected.afterRelease);
        } finally {
          finishRelease.resolve();
          await runAfterGestureLanesV1(gestureRoot, async () => {});
        }
      });
    }
  }
});

describe("window catalogue input", () => {
  for (const row of catalogue.states) {
    it(row.active ? "keeps values on the running interaction" : "keeps tool activation off the idle search surface", async () => {
      const handled = vi.fn();
      const saved = vi.fn();
      const action = { controllerId: "cad", action: "engagementSubmit" };
      const spec = windowEngagementToSearchSpec(
        gestureRoot,
        { sessionActive: row.active, input: { id: "cad-line", onSubmit: action, onRepeatLast: { ...action, action: "engagementRepeatLast" } }, possibleEngagements: row.entries },
        handled,
        catalogue.commands.map(command => ({ ...command, onSelect: saved })),
        names, true,
      );
      expect(spec?.surface ?? null).toBe(row.expectedSurface);
      expect(spec?.possibles?.map(possible => possible.id)).toEqual(row.expectedRows);
      expect(Boolean(spec?.input?.onRepeatLast)).toBe(row.repeat);
      if (row.submit === "none") {
        expect(spec?.input?.onSubmit).toBeUndefined();
        spec?.possibles?.[0]?.onSelect?.();
        expect(saved).toHaveBeenCalledOnce();
        expect(handled).not.toHaveBeenCalled();
      } else {
        spec?.input?.onSubmit?.("2.75");
        await runAfterGestureLanesV1(gestureRoot, async () => undefined);
        expect(handled).toHaveBeenCalledTimes(1);
        expect(handled).toHaveBeenCalledWith({ ...action, args: { value: "2.75" } });
      }
    });
  }
});
