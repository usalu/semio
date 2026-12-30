/** 🌍️ Catalog coverage, native palette schema and true-north geometry. */
import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import Ajv2020 from "ajv/dist/2020";
import { getHouseSite, houseViewVector, housePlantSeasonAtDay } from "../../🔨️modules/🗂️catalog/🏠️house/🌍️context/🟦️.ts";
import schema from "../../🔨️modules/🗂️catalog/🏠️house/🌍️context/🧬️schema/🔣️.json";
import profiles from "../../🔨️modules/🗂️catalog/🏠️house/🌍️context/🔣️.json";
import reliefSchema from "../../🔨️modules/🗂️catalog/🏠️house/🏞️landscape/🧬️schema/🔣️relief.schema.json";
import relief from "../../🔨️modules/🗂️catalog/🏠️house/🏞️landscape/🔣️relief.json";
import { fixture } from "../🧰️support/🧰️.ts";

const orientations = fixture<Record<string, readonly [number, number]>>("🌍️house-sites");

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "site-catalog": {
      subject: () => {
        const validate = new Ajv2020().compile(schema);
        assert.ok(validate(profiles), JSON.stringify(validate.errors));
        const entries = readdirSync(new URL("../../🗂️catalog/🏠️houses/", import.meta.url), { withFileTypes: true });
        const ids = entries.filter((entry) => entry.isDirectory()).map((entry) => entry.name).sort();
        assert.deepEqual(Object.keys(profiles).sort(), ids);
        const coordinates = new Set<string>();
        const plants = ids.map((id) => {
          const site = getHouseSite(id);
          assert.ok(site, id);
          coordinates.add(`${site.latitude},${site.longitude}`);
          assert.doesNotThrow(() => new Intl.DateTimeFormat("en", { timeZone: site.timeZone }));
          const tree = site.garden.plants.tree;
          assert.equal(housePlantSeasonAtDay(site, tree, 15).foliage, tree.habit === "evergreen" ? 1 : 0);
          assert.equal(housePlantSeasonAtDay(site, tree, 196).foliage, 1);
          assert.ok(housePlantSeasonAtDay(site, site.garden.plants.flower, [1,32,60,91,121,152,182,213,244,274,305,335][site.garden.plants.flower.bloomMonths[0]! - 1]! + 14).flowering);
          const species = new Set(Object.values(site.garden.plants).map((plant) => plant.scientificName));
          assert.equal(species.size, 6);
          return [id, species.size];
        });
        assert.equal(coordinates.size, ids.length);
        assert.equal(getHouseSite("constructor"), undefined);
        return { projection: { ids, coordinates: coordinates.size, plants } };
      },
    },
    "site-relief": {
      subject: () => {
        const validate = new Ajv2020().compile(reliefSchema);
        assert.ok(validate(relief), JSON.stringify(validate.errors));
        assert.deepEqual(Object.keys(relief).sort(), Object.keys(profiles).sort());
        const projection = Object.entries(relief).sort(([a], [b]) => a.localeCompare(b)).map(([id, sample]) => {
          const site = getHouseSite(id);
          assert.ok(site, id);
          assert.deepEqual(sample.at, [site.longitude, site.latitude], id);
          assert.equal(site.elevationM, Math.round(sample.originM), id);
          assert.deepEqual(sample.bearings, Array.from({ length: 16 }, (_, index) => (site.viewAzimuth + index * 22.5) % 360), id);
          assert.ok(sample.distancesM.every((distance, index, rings) => index === 0 || distance > rings[index - 1]!), id);
          const cells = sample.elevationM.flat();
          const measured = cells.filter((height) => height !== null);
          assert.ok(measured.length >= 16, id);
          return [id, sample.originM, Math.min(...measured), Math.max(...measured), cells.length - measured.length];
        });
        return { projection };
      },
    },
    "site-bearing": {
      subject: () => {
        const ids = Object.keys(profiles).sort();
        assert.deepEqual(ids, Object.keys(orientations).sort());
        const projection = ids.map((id) => {
          const site = getHouseSite(id);
          assert.ok(site, id);
          const vector = houseViewVector(site).map((value) => Math.round(value * 1e5) / 1e5 + 0);
          assert.deepEqual(vector, orientations[id], id);
          return [id, vector];
        });
        return { projection };
      },
    },
  },
});
