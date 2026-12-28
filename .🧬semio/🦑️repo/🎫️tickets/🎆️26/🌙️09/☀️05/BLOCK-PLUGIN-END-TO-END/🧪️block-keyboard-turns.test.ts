import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import cases from "./🔣️block-keyboard-turns.json" with { type: "json" };
import { createShellKeyboardV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⏸️held-command/🟦️.ts";
import { createInputBarrierV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🚦️input-order/🟦️.ts";

test("the shell creates the keyboard from the same barrier that observes queued turns", async () => {
  const source = readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧩️shell-core-state/🟦️.ts", "utf8");
  expect(source).toContain("createShellKeyboardV1(inputBarrier)");
  const barrier = createInputBarrierV1();
  const keyboard = createShellKeyboardV1(barrier);
  const seen: string[] = [];
  const run = cases.map(row => keyboard.enqueue(async () => { seen.push(row.action); return row.value; }));
  expect(barrier.pending()).toBe(true);
  expect(await Promise.all(run)).toEqual(cases.map(row => row.value));
  expect(seen).toEqual(cases.map(row => row.action));
  expect(barrier.pending()).toBe(false);
});
