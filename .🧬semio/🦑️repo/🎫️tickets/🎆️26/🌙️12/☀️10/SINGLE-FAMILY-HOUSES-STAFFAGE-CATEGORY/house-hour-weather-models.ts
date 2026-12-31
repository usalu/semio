/** 🏘️ Check all contextual visitor bodies and their site-plan marks through the authored catalog. */
import assert from "node:assert/strict";
import Ajv2020 from "ajv/dist/2020";
import { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { houseScene } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌳️context/🏞️scene/🟦️.ts";
import { getHouseSite } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌍️context/🟦️.ts";
import { houseAppearance, houseContextTag } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌳️context/🟦️.ts";
import anchors from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌳️context/👥️staffage/📍️anchors/🔣️.json";
import programme from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌳️context/👥️staffage/🔣️.json";
import schema from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌳️context/👥️staffage/🧬️schema/🔣️.json";

const ajv = new Ajv2020();
assert.ok(ajv.validate(schema, programme), JSON.stringify(ajv.errors));
const filter = process.argv[2];
const sites = new Set(Object.keys(programme.houses).filter(id => filter === undefined || id === filter));
assert.ok(sites.size > 0);
const { loaded } = await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT, undefined, sites);
assert.equal(loaded.length, sites.size);
const baseDay = { minC: 12, meanC: 19, maxC: 26, rainMm: 0, soilMm: 0, cloud: 0.3, humidity: 0.6, windMS: 2, snowM: 0 };
const calm = { rainShare: 1, rainMm: 0, windMS: 2, snowM: 0 };
const conditions = [
  { title: "dawn", hour: 8, weather: calm, mark: "walk" },
  { title: "noon", hour: 13, weather: calm },
  { title: "drizzle", hour: 13, weather: { ...calm, rainMm: 3 }, mark: "rain", equipment: "visitor-umbrella" },
  { title: "wind-driven rain", hour: 13, weather: { ...calm, rainMm: 3, windMS: 9 }, mark: "rain" },
  { title: "covered rain", hour: 13, weather: { ...calm, rainMm: 12 }, mark: "indoor", equipment: "visitor-book-left" },
  { title: "severe rain", hour: 13, weather: { ...calm, rainMm: 20 }, mark: "" },
  { title: "heat", hour: 13, weather: calm, hot: true, mark: "rest", equipment: "visitor-bottle" },
  { title: "snow", hour: 13, weather: { ...calm, snowM: 0.05 }, mark: "snow" },
  { title: "night", hour: 2, weather: calm, mark: "" }
] as const;
let count = 0;
for (const { asset } of loaded) {
  const site = getHouseSite(asset.id);
  assert.ok(site);
  const local = programme.houses[asset.id as keyof typeof programme.houses];
  const tags = new Map<string, string>();
  for (const sample of conditions) {
    const day = "hot" in sample ? { ...baseDay, minC: 26, meanC: 31, maxC: 36 } : baseDay;
    const days = Array.from({ length: 365 }, () => day);
    const scene = houseScene(asset, site, { month: 7, day: 15, year: 2028, hour: sample.hour }, sample.weather, { normal: days, actual: days });
    const kind = "mark" in sample ? sample.mark : local.summer;
    const tag = houseContextTag(scene);
    tags.set(sample.title, tag);
    const rep = scene.representations["500"];
    assert.equal(rep.status, "authored");
    const plan = rep.drawings?.find(drawing => drawing.kind === "site-plan");
    assert.ok(plan);
    const markers = plan.geometry.filter(shape => shape.id.startsWith("visitor-"));
    assert.deepEqual(markers.map(shape => shape.id), kind ? ["visitor-" + kind] : [], asset.id + "/" + sample.title + " plan");
    for (const scale of ["50", "100", "200", "500"] as const) {
      const sheet = scene.representations[scale];
      assert.equal(sheet.status, "authored");
      const loggia = anchors[asset.id as keyof typeof anchors];
      const floorPlans = sheet.drawings?.filter(drawing => drawing.kind === "floor-plan") ?? [];
      assert.ok(floorPlans.some(drawing => drawing.storey === loggia.storey), asset.id + "/" + scale + " loggia floor plan");
      for (const drawing of floorPlans) {
        const covered = kind === "indoor" || kind === "rest";
        const onStorey = covered && drawing.storey === loggia.storey;
        assert.deepEqual(drawing.geometry.filter(shape => shape.id.startsWith("visitor-")), onStorey ? markers : [], asset.id + "/" + scale + "/" + drawing.id);
      }
      const volume = scene.volumes[scale];
      assert.equal(volume.status, "authored");
      const visitor = volume.body.filter(solid => solid.id.startsWith("visitor-"));
      assert.equal(visitor.length > 0, Boolean(kind), asset.id + "/" + sample.title + "/" + scale);
      assert.equal(new Set(visitor.map(solid => solid.id)).size, visitor.length);
      if ("equipment" in sample) assert.ok(visitor.some(solid => solid.id.startsWith(sample.equipment)), asset.id + "/" + sample.title);
      if (sample.title === "drizzle") {
        const canopy = visitor.find(solid => solid.id === "visitor-umbrella");
        const mark = markers[0];
        assert.equal(canopy?.kind, "revolve");
        assert.equal(mark?.kind, "poly");
        const peakRadius = Math.max(...canopy.profile.map(([, radius]) => radius));
        const [x, , z] = canopy.origin;
        assert.equal(mark.points.length, 24);
        assert.ok(mark.points.every(([a, b]) => Math.abs(Math.hypot(a - x, b - z) - peakRadius) < 1e-8), asset.id + " canopy projection");
      }
      if (sample.title === "wind-driven rain") assert.ok(visitor.every(solid => !solid.id.startsWith("visitor-umbrella")));
      count++;
    }
    const appearance = houseAppearance(scene)?.staffage;
    assert.ok(appearance);
    if (kind === "indoor" || kind === "rest") assert.ok(appearance.covered);
  }
  assert.notEqual(tags.get("drizzle"), tags.get("wind-driven rain"));
  assert.notEqual(tags.get("covered rain"), tags.get("severe rain"));
  console.log(asset.id, conditions.length, "conditions verified at four scales");
}
console.log(count, "model and plan combinations verified");
