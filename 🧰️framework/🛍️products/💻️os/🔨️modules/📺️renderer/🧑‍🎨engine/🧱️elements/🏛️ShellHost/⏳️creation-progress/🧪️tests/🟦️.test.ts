/** 🔬️ A quick creation is never listed; a slow one is listed with its steps and can be cancelled. */
import { expect, test } from "bun:test";
import { createCreationProgressV1, CreationCancelledErrorV1, creationLineV1 } from "../🟦️.ts";
import fixtures from "./🧫️fixtures/🔣️.json" with { type: "json" };

function clock() {
  let due: (() => void) | null = null;
  return { port: { setTimer: (run: () => void) => (due = run), clearTimer: () => { due = null; } }, elapse: () => due?.() };
}

for (const row of fixtures.lines) test(row.name, () => expect(creationLineV1(row.creation, row.locale)).toBe(row.line));

test("a creation that settles before the bound is never listed", async () => {
  const creations = createCreationProgressV1(clock().port);
  let published = 0;
  creations.subscribe(() => { published += 1; });
  expect(await creations.run("Poster", 7, new AbortController().signal, async () => "made")).toBe("made");
  expect([published, creations.running()]).toEqual([0, []]);
});

test("a slow creation shows its steps, is cancelled at the next boundary and leaves the list", async () => {
  const time = clock();
  const creations = createCreationProgressV1(time.port);
  let release!: () => void;
  const held = new Promise<void>((resolve) => { release = resolve; });
  const run = creations.run("Poster", 7, new AbortController().signal, async (signal, step) => {
    step(1);
    await held;
    signal.throwIfAborted();
    return "made";
  });
  time.elapse();
  expect(creations.running()).toEqual([{ id: 1, name: "Poster", done: 1, total: 7, cancelling: false }]);
  creations.cancel(1);
  expect(creations.running()[0]!.cancelling).toBe(true);
  release();
  await expect(run).rejects.toBeInstanceOf(CreationCancelledErrorV1);
  expect(creations.running()).toEqual([]);
});
