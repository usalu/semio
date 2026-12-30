import assert from "node:assert/strict";
import test from "node:test";
import { clickObservedPhoto } from "./pages-photo-hit.mjs";
import rows from "./pages-photo-hit-dec28.json" with { type: "json" };

for (const row of rows) test(row.name, async () => {
  const box = { x: 41, y: 120, width: 420, height: 360 }, moves = [], clicks = [];
  let active;
  const canvas = {
    boundingBox: async () => box,
    evaluate: async (run, args) => {
      assert.deepEqual([args.x, args.y], active);
      const sample = row.samples[Math.min(row.samples.length - 1, moves.length - 1)];
      const eventSource = { contains: node => node === element }, overlay = { contains: () => false };
      const host = { getAttribute: name => name === "data-viewport-reference-hit" ? sample.id : null,
        contains: node => [element, eventSource, overlay].includes(node) };
      const element = {
        contains: node => node === element,
        closest: () => host,
        ownerDocument: { elementFromPoint: () => sample.eventSource ? eventSource : sample.canvas ? element : overlay },
      };
      return run(element, args);
    },
  };
  const page = { mouse: {
    move: async (...point) => { active = point; moves.push(point); },
    click: async (...point) => clicks.push(point),
  } };
  if (row.clickIndex === null) {
    await assert.rejects(clickObservedPhoto(page, canvas, "view-1"), /no pointer hit/u);
    assert.deepEqual(clicks, []);
    assert.ok(moves.length > 3 && moves.length <= 60);
  } else {
    const evidence = await clickObservedPhoto(page, canvas, "view-1");
    assert.equal(evidence.attempts, row.clickIndex + 1);
    assert.deepEqual(clicks, [[...moves[row.clickIndex], { button: "left" }]]);
  }
  assert.ok(moves.every(([x, y]) => x > box.x && x < box.x + box.width && y > box.y && y < box.y + box.height));
});

test("an abort after pointer observation cannot click the canvas", async () => {
  const controller = new AbortController(), reason = new Error("cancel physical check"), calls = [];
  const page = { mouse: { move: async () => calls.push("move"), click: async () => calls.push("click") } };
  const canvas = {
    boundingBox: async () => ({ x: 0, y: 0, width: 100, height: 100 }),
    evaluate: async () => { controller.abort(reason); return true; },
  };
  await assert.rejects(clickObservedPhoto(page, canvas, "view-1", controller.signal), error => error === reason);
  assert.deepEqual(calls, ["move"]);
});
