/** 🌱️ House phenology: bounded stage values and independently checked cumulative heat. */
import assert from "node:assert/strict";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import profiles from "../../🔨️modules/🗂️catalog/🏠️house/🌍️context/🔣️.json";
import { getHouseSite, housePhenologyShift, housePlantSeasonAtDay, type HousePlantRole } from "../../🔨️modules/🗂️catalog/🏠️house/🌍️context/🟦️.ts";
import fixture from "../../🧫️fixtures/🌱️house-phenology/🔣️.json";

const year = (meanC: number) => Array.from({ length: 365 }, () => ({ meanC }));

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "house-phenology-shift": {
      subject: () => ({ projection: fixture.shift.map(({ start, normalC, actualC }) => housePhenologyShift(start, { normal: year(normalC), actual: year(actualC) })) }),
    },
    "house-phenology-states": {
      subject: () => {
        for (const id of Object.keys(profiles)) {
          const site = getHouseSite(id)!;
          for (const plant of Object.values(site.garden.plants)) for (let day = 1; day <= 365; day++) {
            const state = housePlantSeasonAtDay(site, plant, day);
            assert.ok([0, 0.25, 0.5, 0.75, 1].includes(state.foliage));
            assert.ok([0, 0.25, 0.5, 0.75, 1].includes(state.flowerProgress));
            assert.match(state.color, /^#[0-9a-f]{6}$/u);
            assert.equal(state.flowering, state.flowerProgress > 0);
            if (plant.habit === "evergreen") assert.equal(state.foliage, 1);
          }
        }
        const site = getHouseSite("slope-cantilever-house")!;
        const bulb = site.garden.plants.flower;
        assert.ok(housePlantSeasonAtDay(site, bulb, 90).flowering);
        assert.equal(housePlantSeasonAtDay(site, bulb, 210).foliage, 0);
        return { projection: fixture.states.map(({ site: id, slot, day }) => { const site = getHouseSite(id)!; return housePlantSeasonAtDay(site, site.garden.plants[slot as HousePlantRole], day); }) };
      },
    },
  },
});
