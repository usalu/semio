/** 🚪️ The typed line reaches the program in input order with the canvas: Escape pressed while pointer moves are still owed
 * cannot be overtaken by them, which left a snap label standing in the drawing. */
import { describe, expect, it } from "vitest";
import { createGestureSampleLaneV1, registerGestureLaneV1 } from "../../../🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import { windowEngagementToSearchSpec } from "../../🛣️route-and-chrome/🟦️.tsx";

const gestureRoot = {};

const action = (name: string) => ({ controllerId: "c", action: name });

describe("engagement line order", () => {
  it("sends Escape and a typed line after the pointer moves given before them", async () => {
    const wire: string[] = [], settle: (() => void)[] = [];
    const lane = createGestureSampleLaneV1<number, undefined>({ send: (item) => { wire.push(item.phase); return new Promise<void>((resolve) => settle.push(resolve)); } });
    registerGestureLaneV1(gestureRoot, lane as never);
    const spec = windowEngagementToSearchSpec(gestureRoot, { input: { id: "line", value: "", onSubmit: action("engagementSubmit"), onAbort: action("canvasEscape") } } as never, (sent) => wire.push(sent.action));
    lane.offer(1);
    lane.offer(2);
    spec!.input!.onSubmit!("3");
    spec!.input!.onAbort!();
    expect(wire).toEqual(["live"]);
    for (let turn = 0; turn < 8; turn += 1) {
      settle.shift()?.();
      await new Promise((resolve) => setTimeout(resolve));
    }
    expect(wire).toEqual(["live", "live", "engagementSubmit", "canvasEscape"]);
  });

  it("sends at once while no pointer input is owed", () => {
    const wire: string[] = [];
    windowEngagementToSearchSpec(gestureRoot, { input: { id: "line", value: "", onAbort: action("canvasEscape") } } as never, (sent) => wire.push(sent.action))!.input!.onAbort!();
    expect(wire).toEqual(["canvasEscape"]);
  });
});
