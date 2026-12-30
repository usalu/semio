import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";
import test from "node:test";

const { events } = JSON.parse(await readFile(new URL("./draw-raster-schedule-neutral-dec30.json", import.meta.url)));
const same = (a, b) => a !== null && b !== null && a[0] === b[0] && a[1] === b[1];
test("superseded detail work never publishes across viewport, document or close", () => {
  let visible = null, pending = null, counter = 0, closed = false;
  for (const [index, event] of events.entries()) {
    if (event.request) {
      assert.equal(closed, false);
      if (!same(pending?.key ?? null, event.request)) {
        pending = same(visible, event.request) ? null : { key: event.request, id: ++counter };
      }
    } else if (event.complete !== undefined) {
      if (pending?.id === event.complete && !closed) { visible = pending.key; pending = null; }
    } else if (event.close) { closed = true; pending = null; visible = null; }
    assert.deepEqual(pending?.id ?? null, event.job, `job after event ${index}`);
    assert.deepEqual(visible, event.visible, `visible after event ${index}`);
  }
});
