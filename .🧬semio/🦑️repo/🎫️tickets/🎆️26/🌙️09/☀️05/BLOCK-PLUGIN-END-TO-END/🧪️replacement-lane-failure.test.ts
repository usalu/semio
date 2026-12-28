import { expect, test } from "bun:test";
import { DocumentAttachmentLaneV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts";

test("the real attachment lane hides a close failure from drain and cannot bind over the failed detach", async () => {
  const events: string[] = [];
  const lane = new DocumentAttachmentLaneV1(async () => { events.push("detach"); throw Error("detach failed"); });
  await lane.attach("old", () => true, async () => { events.push("old attached"); });
  await expect(lane.close("old")).rejects.toThrow("detach failed");
  await expect(lane.drain()).resolves.toBeUndefined();
  await expect(lane.attach("restored", () => true, async () => { events.push("restored attached"); })).rejects.toThrow("detach failed");
  expect(events).toEqual(["old attached", "detach", "detach"]);
  expect(lane.idle).toBe(false);
});
