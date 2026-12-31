/** 🎨️ Verify the visitor is carried into every authored palette and modeled scale. */
import assert from "node:assert/strict";
import { availableStyles, DEFAULT_CATALOG_ROOT, loadCatalogFromFiles, loadStyles, readRendition } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { getHouseSite } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌍️context/🟦️.ts";
import { houseScene } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌳️context/🏞️scene/🟦️.ts";
import { withHouseStyle } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌳️context/🟦️.ts";

const id = process.argv[2];
assert.ok(id);
const { loaded: [house] } = await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT, undefined, new Set([id]));
assert.ok(house);
const site = getHouseSite(id);
assert.ok(site);
const styles = await loadStyles();
const calendar = { year: 2028, month: 7, day: 15, hour: 13 };
const rain = houseScene(house.asset, site, calendar, { rainShare: 1, rainMm: 3, windMS: 2, snowM: 0 });
const night = houseScene(house.asset, site, { ...calendar, hour: 2 }, { rainShare: 1, rainMm: 0, windMS: 2, snowM: 0 });
let inspected = 0;
for (const styleId of await availableStyles(house.categoryFolder, house.asset.id)) {
  if (styleId === "realistic") continue;
  const document = await readRendition(house.categoryFolder, house.asset.id, styleId);
  const style = styles.find(entry => entry.style.id === styleId)?.style;
  assert.ok(document && style);
  const styling = { style, rendition: document.rendition };
  const wet = withHouseStyle(rain, styling).rendition;
  const dark = withHouseStyle(night, styling).rendition;
  for (const [scale, volume] of Object.entries(wet.volumes)) {
    if (!volume) continue;
    const visitor = volume.body.filter(solid => solid.id.startsWith("visitor-"));
    assert.ok(visitor.some(solid => solid.id === "visitor-umbrella"), styleId + "/" + scale);
    assert.ok(visitor.every(solid => Object.hasOwn(style.swatches, solid.swatch)), styleId + "/" + scale);
    assert.ok(dark.volumes[scale]?.body.every(solid => !solid.id.startsWith("visitor-")), styleId + "/" + scale);
    inspected++;
  }
}
assert.ok(inspected > 0, id);
console.log(id, inspected, "authored style and scale combinations verified");
