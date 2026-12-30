import assert from "node:assert/strict";
import { test } from "bun:test";
import { resolve } from "node:path";
const { createHeldMediaV1 } = await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛬️media-intake/🟦️.ts"));
const cases = await Bun.file(new URL("./held-media-claim-cases.json", import.meta.url)).json();
for (const [name, oldController, controller, oldRoute, route, legacyFile] of cases) test(name, async () => {
  const held = createHeldMediaV1({ claimMs: 8 });
  const first = new File(["first"], "first.png"), second = new File(["second"], "second.png");
  const entries = [first, second].map(file => ({ call:{ action:"insert-image", delivers:route, args:{} },file }));
  let dispatched = 0;
  let observed;
  const inserted = await held.deliver(controller, entries, () => {
    dispatched += 1;
    if (dispatched === 2) {
      const delayed = held.claim(oldController, oldRoute);
      observed = delayed?.file.name ?? null;
      if (delayed) delayed.settle(true);
      else held.claim(controller, route)?.settle(true);
    }
    return { kind:"applied" };
  });
  assert.equal(dispatched, 2);
  assert.equal(inserted, 1);
  assert.equal(observed, legacyFile);
});
