import assert from "node:assert/strict";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import test from "node:test";
import cases from "./world-reference-hit-dec28.json" with { type: "json" };
const { createWorldReferenceHitV1 } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🖼️reference-hit/🟦️.ts")));
for (const row of cases) test(row.name, () => {
  const values = new Map(), notifications = [], owners = { old: {}, new: {} };
  const element = { setAttribute: (key, value) => values.set(key, value), removeAttribute: key => values.delete(key) };
  const hit = createWorldReferenceHitV1(() => element, value => notifications.push(value));
  for (const event of row.events) {
    hit.onHover(event.id, owners[event.owner]);
    assert.equal(values.get("data-viewport-reference-hit") ?? null, event.expected);
  }
  assert.deepEqual(notifications, row.notifications);
  hit.onHover("view-1", owners.old); hit.clear();
  assert.equal(values.has("data-viewport-reference-hit"), false);
});
