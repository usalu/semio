/** 🗺️ Observed places against the suitability verdict: where each plant grows and fails according to a cited page, compared with scipy, numpy and shapely.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ./🐍️.py — the oracle
 */
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Station } from "../../🧬️schema/🌍️climate/🟦️.ts";
import type { Habitat } from "../../🧬️schema/🌱️habitat/🟦️.ts";
import { NORMAL_WEATHER, dailyClimate } from "../../🔨️modules/🌍️climate/🟦️.ts";
import { suitabilityOf, type Verdict } from "../../🔨️modules/🌸️phenology/🌍️suitability/🟦️.ts";

type Row = { readonly plant: string; readonly station: string; readonly expect: "grows" | "edge" | "fails"; readonly irrigated: boolean; readonly reference: string; readonly shows: string };
type Places = { readonly verdicts: Record<Row["expect"], readonly Verdict[]>; readonly references: Record<string, { readonly citation: string; readonly url: string }>; readonly rows: readonly Row[] };

const read = (path: string): any => JSON.parse(readFileSync(new URL(path, import.meta.url), "utf8"));
const fx = read("../../🧫️fixtures/🌱️habitat-places/🔣️.json") as Places;
const stations = new Map((read("../../🗂️catalog/🌍️climate/🔣️.json").stations as Station[]).map((station) => [station.id, station]));
const habitats = new Map<string, Habitat>(
  readdirSync(new URL("../../🗂️catalog/🌳️vegetation/", import.meta.url))
    .sort()
    .map((plant) => [plant, read(`../../🗂️catalog/🌳️vegetation/${plant}/🌱️habitat/🔣️.json`).habitat as Habitat]),
);

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    places: {
      subject: () => {
        const projection = fx.rows.map((row) => {
          const station = stations.get(row.station)!;
          const weather = { ...NORMAL_WEATHER, irrigated: row.irrigated };
          const place = { longitude: station.at[0], latitude: station.at[1], elevationM: station.elevationM };
          return { plant: row.plant, station: row.station, verdict: suitabilityOf(habitats.get(row.plant)!, station.normals, dailyClimate(station.normals, weather), weather, place).verdict };
        });
        const wrong = projection.filter((judged, i) => !fx.verdicts[fx.rows[i]!.expect].includes(judged.verdict));
        assert.deepEqual(wrong, []);
        return { projection };
      },
    },
    coverage: {
      subject: () => {
        const projection = [...habitats.keys()].map((plant) => {
          const rows = fx.rows.filter((row) => row.plant === plant);
          const fails = rows.filter((row) => row.expect === "fails").length;
          return { plant, grows: rows.length - fails, fails };
        });
        assert.deepEqual(projection.filter((entry) => entry.grows < 4 || entry.fails < 3), []);
        assert.deepEqual(fx.rows.filter((row) => !habitats.has(row.plant) || !stations.has(row.station) || !fx.references[row.reference]?.url.startsWith("http") || !row.shows), []);
        assert.equal(new Set(fx.rows.map((row) => `${row.plant} ${row.station}`)).size, fx.rows.length);
        return { projection };
      },
    },
  },
});
