/** 🚲 Check drawable poses and depth orders on the two assets identified in the December handoff. */
import assert from "node:assert/strict";
import { VIEWS, drawings, evaluate, files, itemsOf, load } from "../../☀️23/COMPLETE-USED-AND-RECLAIMED-STAFFAGE-COLLECTIONS/🧰️turned-paint-order/common.ts";

const { depthOrder } = await load("🎨️depiction/🧊️depth/🟦️.ts");
for (const slug of ["reclaimed-cast-iron-bathtub", "person-pushing-bicycle"]) {
  const { loaded } = await files.loadCatalogFromFiles(files.DEFAULT_CATALOG_ROOT, undefined, new Set([slug]));
  const entry = loaded.find(({asset}) => asset.id === slug);
  const variants = await drawings(entry);
  assert.equal(variants.length, 6);
  for (const { id, styling } of variants) {
    let count = 0;
    for (const denominator of [50, 100, 200, 500]) {
      for (const { id: pose } of entry.asset.poses) {
        const state = evaluate(entry.asset, { kind: "pose", pose }, { kind: "scale", scale: { denominator } }, styling);
        for (const view of VIEWS) {
          const items = itemsOf(state, view);
          assert.ok(items.length, [slug,id,denominator,pose,view].join(" "));
          const order = depthOrder(state, view, items);
          assert.deepEqual([...order].sort((a,b) => a-b), [...items.keys()]);
          count++;
        }
      }
    }
    console.log(slug, id, count);
  }
}
