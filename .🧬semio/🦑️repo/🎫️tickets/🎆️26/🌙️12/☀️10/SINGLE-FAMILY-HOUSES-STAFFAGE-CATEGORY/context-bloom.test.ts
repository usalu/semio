import { test, expect } from "bun:test";
import { Color } from "three";
import { houseContext, houseGardenSeason } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌳️context/🟦️.ts";
import { getHouseSite } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌍️context/🟦️.ts";
import { floralDisplay } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌳️context/🌸️bloom/🟦️.ts";
import data from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🌳️house-context/🔣️.json";

for (const role of ["tree", "shrub", "flower", "grass"] as const) test("daily bloom " + role, () => {
  const asset = { id: "garden-veranda-house" };
  const site = getHouseSite(asset.id)!;
  const material = "site-" + site.garden.plants[role].flowerColor.slice(1).toLowerCase();
  const prefix = "garden-" + role + "-";
  const counts = new Map<number, number>();
  for (let day = 1; day <= 365 && counts.size < 5; day++) {
    const season = houseGardenSeason(site, day);
    const stage = season.plants.get(role)!.flowerProgress;
    if (counts.has(stage)) continue;
    const { solids } = houseContext(asset, 6, "walk", season);
    counts.set(stage, solids.filter(s => s.id.startsWith(prefix) && s.material === material && s.kind === "ellipsoid").length);
  }
  const observed = data.bloomIntensity.map(stage=>counts.get(stage)!);
  expect(counts.size).toBe(5);
  expect(observed[0]).toBe(0);
  for(let i=1;i<5;i++) expect(observed[i]).toBeGreaterThan(observed[i-1]);
});

test("full-size summer heads and no winter flowers", () => {
  const asset = { id: "garden-veranda-house" };
  const heads = (month: number) => houseContext(asset, month).solids.filter(s => s.id.startsWith("garden-flower-") && s.id.includes("-head-"));
  expect(heads(1).length).toBe(0);
  const summer = heads(7);
  expect(summer.length).toBeGreaterThan(0);
  expect(summer.every(s => s.kind === "ellipsoid" && s.radii[0] === 0.082 && s.radii[1] === 0.065)).toBeTrue();
});

for (const {parts, crowns, counts} of data.bloomSamples) test((crowns ? "crowns-" : "heads-")+parts, () => {
  for (let specimen=0; specimen<20; specimen++) {
    let previous: number[] = [];
    for (const [j, progress] of data.bloomIntensity.entries()) {
      const { indices, plan } = floralDisplay(parts, crowns, specimen, progress, "#345678", "#c5e1fd");
      if (specimen===0) expect(indices.length).toBe(counts[j]);
      expect(indices.every(i=>i>=0 && i<parts)).toBeTrue();
      expect(previous.every(i=>indices.includes(i))).toBeTrue();
      expect(new Set(indices).size).toBe(indices.length);
      const colour = new Color("#345678").convertLinearToSRGB().lerp(new Color("#c5e1fd").convertLinearToSRGB(),indices.length/parts);
      const actual = new Color(plan).convertLinearToSRGB();
      expect(Math.max(...actual.toArray().map((c,i)=>Math.abs(c-colour.toArray()[i])))).toBeLessThan(0.002);
      previous = indices;
    }
  }
});
