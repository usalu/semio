/** ✋️ Law: a key that waits for the release runs after the held press ended, however it ended, and at once without a press. */
import { expect, test } from "bun:test";
import { createGestureSampleLaneV1, registerGestureLaneV1, runAfterReleaseV1 } from "../../🟦️.ts";

for (const ends of ["end", "cancel", "drop"] as const) {
  test(`a waiting key runs after the press ${ends}s`, async () => {
    const root = {};
    const order: string[] = [];
    const lane = createGestureSampleLaneV1<number, null>({ send: (item) => void order.push(item.phase) });
    const unregister = registerGestureLaneV1(root, lane);
    lane.begin(1, 0, null);
    const done = runAfterReleaseV1(root, async () => void order.push("key"));
    await Promise.resolve();
    expect(order).toEqual(["begin"]);
    if (ends === "end") lane.end(1, null);
    else if (ends === "cancel") lane.cancel(null);
    else lane.drop();
    await done;
    expect(order.at(-1)).toBe("key");
    await runAfterReleaseV1(root, async () => void order.push("free"));
    expect(order.at(-1)).toBe("free");
    unregister();
  });
}
