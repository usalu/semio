/** 📚️ The palette's commands in the window search: below the tools while no tool runs, never while one does. */
import { describe, expect, it, vi } from "vitest";
import { type ActionDescriptor, type WindowEngagement } from "@semio-tech/framework";
import { createGestureSampleLaneV1, registerGestureLaneV1, runAfterGestureLanesV1 } from "../../../../🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import { windowEngagementToSearchSpec, windowEngagementToSpec, windowSearchCommandsV1 } from "../../🟦️.tsx";
import selectionOrder from "../🧫️fixtures/window-engagement-order.json" with { type: "json" };

const commands = windowSearchCommandsV1([
  { id: "command.group", label: "Gruppieren", menu: { shortcut: "Cmd+G" }, onSelect: vi.fn() },
  { id: "window-action.wall", label: "Wall…", onSelect: vi.fn() },
  { id: "panel.history", label: "History", onSelect: vi.fn() },
]);
const engagement = (sessionActive: boolean) => ({ sessionActive, input: { id: "engagement-input" }, possibleEngagements: [{ id: "building.placeWall", label: "Wall", detail: "w" }] });

describe("window search commands", () => {
  it("takes the commands and window actions of the palette", () => {
    expect(commands.map((command) => [command.id, command.keys])).toEqual([["command.group", "Cmd+G"], ["window-action.wall", undefined]]);
  });

  it("lists them below the tools, leaving out what a tool row already offers", () => {
    const spec = windowEngagementToSearchSpec(engagement(false), vi.fn(), commands);
    expect(spec?.possibles?.map((row) => [row.id, row.command ?? false])).toEqual([["building.placeWall", false], ["command.group", true]]);
  });

  it("offers none while a tool waits for a value or an option", () => {
    expect(windowEngagementToSearchSpec(engagement(true), vi.fn(), commands)?.possibles?.map((row) => row.id)).toEqual(["building.placeWall"]);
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
          ? windowEngagementToSearchSpec(state, onAction)?.possibles?.[0]?.onSelect
          : windowEngagementToSpec(state, onAction)?.options?.[0]?.onPress;

        registerGestureLaneV1(lane as never);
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
          await runAfterGestureLanesV1(async () => {});
        }
      });
    }
  }
});
