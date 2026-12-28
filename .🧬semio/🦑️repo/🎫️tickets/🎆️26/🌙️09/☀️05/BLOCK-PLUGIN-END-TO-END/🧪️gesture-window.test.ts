import { expect, test } from "bun:test";
import { z } from "zod";
import { gestureWindowV1, registerGestureProbeV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⌨️gesture-keys/🟦️.ts";
import input from "./🔣️gesture-window.json" with { type: "json" };

const fixture = z.object({
  windows: z.array(z.object({ id: z.string().min(1), running: z.boolean() })),
  cases: z.array(z.object({ ids: z.array(z.string().nullable()), expected: z.string().nullable() })),
}).parse(input);

test("gesture commands select the first addressed window with a live gesture", () => {
  const remove = fixture.windows.map(window => registerGestureProbeV1(window.id, () => ({ running: window.running, cycle: false })));
  try {
    for (const { ids, expected } of fixture.cases) {
      expect(gestureWindowV1(ids)).toBe(expected);
    }
    remove[1]!();
    expect(gestureWindowV1(fixture.cases[0]!.ids)).toBe("other");
  } finally {
    for (const stop of remove) stop();
  }
});
