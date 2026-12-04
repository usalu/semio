import { expect, test } from "bun:test";
import refreshPollCase from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧵️turn-dispatch/🧫️refresh-poll.json";


test("independent priority queue agrees with refresh and poll order", async () => {
  const { priorityQueue } = await import("async");
  const order = ["refresh-1"];
  const queue = priorityQueue(async (name: string) => { order.push(name); }, 1);
  queue.pause();
  queue.push("poll", 1);
  queue.push("refresh-2", 1);
  queue.push("input", 0);
  const done = queue.drain();
  queue.resume();
  await done;
  expect(order).toEqual(refreshPollCase.expected);
});
