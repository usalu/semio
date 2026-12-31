/** 🌸️ Phenology and suitability: degree days against numpy, regions against shapely, habitat documents against ajv, and the authored vectors of calendar and verdicts.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ./🐍️.py — the numpy, shapely and python-jsonschema oracle
 */
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Station } from "../../🧬️schema/🌍️climate/🟦️.ts";
import type { Habitat } from "../../🧬️schema/🌱️habitat/🟦️.ts";
import { NORMAL_WEATHER, dailyClimate, type DayClimate } from "../../🔨️modules/🌍️climate/🟦️.ts";
import { LEAF_KILL_C, beginOf, chillOf, chillWeight, yearOf } from "../../🔨️modules/🌸️phenology/🟦️.ts";
import { REASON_CODES, REASON_TITLES, factsOf, hardinessZoneOf, inRing, suitabilityOf } from "../../🔨️modules/🌸️phenology/🌍️suitability/🟦️.ts";
import { habitatIssues, habitatValidator } from "../../🔨️modules/🌸️phenology/🩺️check/🟦️.ts";

const read = (path: string): any => JSON.parse(readFileSync(new URL(path, import.meta.url), "utf8"));
const fx = read("../../🧫️fixtures/🌸️phenology/🔣️.json");
const habitat = fx.habitat as Habitat;
const stations = new Map((read("../../🧫️fixtures/🌍️climate/🔣️.json").stations as Station[]).map((station) => [station.id, station]));
const document = { $schema: "-", version: "semio.staffage-habitat/v1", habitat };

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "degree-days": {
      subject: () => {
        const { meanC, baseC, sumK, dormantBelowC } = fx.series;
        const days: DayClimate[] = Array.from({ length: 365 }, (_, day) => {
          const mean = meanC.mean - meanC.amplitude * Math.cos((2 * Math.PI * (day - (meanC.coldestDay - 1))) / 365);
          return { minC: mean, meanC: mean, maxC: mean, rainMm: 2, soilMm: 2, cloud: 0.5, humidity: 0.7, windMS: 1, snowM: 0 };
        });
        const stage = habitat.calendar[0]!;
        const year = yearOf({ ...habitat, calendar: [{ ...stage, id: "dormant", all: [{ kind: "mean", when: "below", valueC: dormantBelowC }] }, { ...stage, id: "flush", all: [{ kind: "warmth", since: "dormant", baseC, sumK }] }] }, days, 50);
        const facts = factsOf(days);
        const projection = { dormant: beginOf(year, "dormant"), flush: beginOf(year, "flush"), warmthK: Math.round(facts.warmthK * 1e6) / 1e6, chillDays: facts.chillDays, chillWeights: (fx.chillTemperaturesC as number[]).map(chillWeight), chillOfRanges: (fx.chillRangesC as [number, number][]).map(([minC, maxC]) => Math.round(chillOf({ minC, maxC }) * 1e6) / 1e6) };
        assert.deepEqual(projection, fx.expected.degreeDays);
        return { projection };
      },
    },
    regions: {
      subject: () => {
        const projection = fx.rings.map((entry: any) => entry.points.map((point: [number, number]) => inRing(entry.ring, point[0], point[1])));
        assert.deepEqual(projection, fx.expected.rings);
        return { projection };
      },
    },
    "habitat-documents": {
      subject: () => {
        const validate = habitatValidator();
        assert.deepEqual(validate(document), []);
        assert.deepEqual(habitatIssues(habitat, habitat.asset, stations), []);
        assert.ok(validate({ ...document, habitat: { ...habitat, extra: 1 } }).length > 0);
        assert.ok(habitatIssues({ ...habitat, authored: "nowhere" }, habitat.asset, stations).length === 1);
        assert.deepEqual(habitatIssues({ ...habitat, estimates: ["climate.warmthK", "site.spacingM", "calendar", "regions.central-europe"] }, habitat.asset, stations), []);
        assert.equal(habitatIssues({ ...habitat, estimates: ["climate.sunshine", "regions.atlantis"] }, habitat.asset, stations).length, 2);
        return { projection: { invalid: [] } };
      },
    },
    calendar: {
      subject: () => {
        const run = (id: string, anomalyK: number) => {
          const station = stations.get(id)!;
          return yearOf(habitat, dailyClimate(station.normals, { ...NORMAL_WEATHER, anomalyK }), station.at[1]);
        };
        const north = run("frankfurt-am-main", 0);
        const south = run("sydney", -9);
        assert.deepEqual(north.stages.map((span) => span.id).sort(), ["autumn", "dormant", "leaf-out", "summer"]);
        assert.equal(north.stuck, undefined);
        const shift = Math.abs(beginOf(north, "leaf-out")! - beginOf(south, "leaf-out")!);
        assert.ok(shift > 120 && shift < 245, `spring shift ${shift}`);
        assert.equal(north.stageAt(beginOf(north, "leaf-out")!).progress, 0);
        assert.ok(north.stageAt(200).progress > 0 && north.stageAt(200).progress < 1);
        const tropics = run(fx.stuck.station, 0);
        assert.equal(tropics.stuck?.stage, fx.stuck.stage);
        assert.ok(tropics.stuck?.trigger);
        assert.deepEqual(tropics.stages, [{ id: habitat.steady, from: 1, to: 365 }]);
        const cairo = stations.get("cairo")!;
        const stage = habitat.calendar[0]!;
        const seasons = { ...habitat, calendar: [{ ...stage, id: "wet", all: [{ kind: "rain", mm: 40 }] }, { ...stage, id: "dry", all: [{ kind: "drought", mm: 20 }] }] } as const satisfies Habitat;
        const wild = yearOf(seasons, dailyClimate(cairo.normals), cairo.at[1]);
        const kept = ([{ irrigated: true }, { shelter: "room" }, { shelter: "greenhouse" }] as const).map((weather) => yearOf(seasons, dailyClimate(cairo.normals, { ...NORMAL_WEATHER, ...weather }), cairo.at[1]));
        const days = dailyClimate(stations.get("frankfurt-am-main")!.normals);
        for (let i = 0; i < 20; i++) yearOf(habitat, days, 50);
        const before = process.cpuUsage();
        for (let i = 0; i < 20; i++) yearOf(habitat, days, 50);
        const used = process.cpuUsage(before);
        const milliseconds = (used.user + used.system) / 1000 / 20;
        assert.ok(milliseconds < 2, `a year takes ${milliseconds} ms of processor time`);
        const spans = (year: ReturnType<typeof yearOf>) => year.stages.map((span) => [span.id, span.from, span.to]);
        const waits = (year: ReturnType<typeof yearOf>) => [year.stuck?.stage, year.stuck?.trigger.kind];
        const projection = { north: spans(north), south: spans(south), tropics: [spans(tropics), waits(tropics)], wild: waits(wild), kept: kept.map(waits) };
        assert.deepEqual(projection, fx.expected.calendar);
        return { projection };
      },
    },
    seasonless: {
      subject: () => {
        const projection = Object.fromEntries(
          fx.seasonless.cases.map((entry: any) => {
            const { mean, amplitude, coldestDay } = entry.weather;
            const days: DayClimate[] = Array.from({ length: 365 }, (_, day) => {
              const meanC = mean - amplitude * Math.cos((2 * Math.PI * (day - (coldestDay - 1))) / 365);
              return { minC: meanC, meanC, maxC: meanC, rainMm: 0, soilMm: entry.soilMm, cloud: 0.5, humidity: 0.7, windMS: 1, snowM: 0 };
            });
            const calendar = entry.calendar.map(([id, all]: [string, unknown]) => ({ ...habitat.calendar[0]!, id, all }));
            const year = yearOf({ calendar, steady: entry.steady, habit: entry.habit, climate: { ...habitat.climate, ...entry.climate } }, days, 0);
            return [entry.id, year.stages.map((span) => [span.id, span.from, span.to])];
          }),
        );
        assert.deepEqual(projection, fx.expected.seasonless);
        const catalog = new Map((read("../../🗂️catalog/🌍️climate/🔣️.json").stations as Station[]).map((station) => [station.id, station]));
        const plant = (asset: string): Habitat => read(`../../🗂️catalog/🌳️vegetation/${asset}/🌱️habitat/🔣️.json`).habitat;
        for (const place of fx.seasonless.places) {
          const station = catalog.get(place.station)!;
          const days = dailyClimate(station.normals);
          const year = yearOf(plant(place.asset), days, station.at[1]);
          const judged = suitabilityOf(plant(place.asset), station.normals, days, NORMAL_WEATHER, { longitude: station.at[0], latitude: station.at[1], elevationM: station.elevationM });
          assert.deepEqual({ ...place, verdict: judged.verdict, stages: year.stages.map((span) => span.id) }, place);
          assert.ok(judged.verdict !== "unsuitable" || judged.reasons.length > 0);
        }
        const plants = readdirSync(new URL("../../🗂️catalog/🌳️vegetation/", import.meta.url)).map(plant);
        const broken: string[] = [];
        for (const id of fx.seasonless.invariants.stations) {
          const station = catalog.get(id)!;
          const days = dailyClimate(station.normals);
          for (const entry of plants) {
            const year = yearOf(entry, days, station.at[1]);
            const short = year.stages.length > 1 && year.stages.some((span) => ((span.to - span.from + 365) % 365) + 1 < 2);
            const order = entry.calendar.map((stage) => stage.id);
            const step = (order.indexOf(year.stageAt(1).stage) - order.indexOf(year.stageAt(365).stage) + order.length) % order.length;
            const frozen = entry.habit === "deciduous" && days.some((day, i) => day.meanC < LEAF_KILL_C && year.stageAt(i + 1).stage !== order[0]);
            if (short || frozen || (step > 1 && year.stageAt(1).stage !== order[0] && year.stageAt(365).stage !== order[0])) broken.push(`${entry.asset} at ${id}`);
          }
        }
        assert.deepEqual(broken, []);
        assert.deepEqual([...REASON_CODES], Object.keys(REASON_TITLES));
        assert.ok(REASON_CODES.every((code) => REASON_TITLES[code].en && REASON_TITLES[code].de && String(REASON_TITLES[code].en) !== REASON_TITLES[code].de));
        return { projection };
      },
    },
    suitability: {
      subject: () => {
        const projection = fx.verdicts.map((vector: any) => {
          const station = stations.get(vector.station)!;
          const days = dailyClimate(station.normals, vector.weather);
          const judged = suitabilityOf(habitat, station.normals, days, vector.weather, { longitude: station.at[0], latitude: station.at[1], elevationM: station.elevationM });
          const codes = judged.reasons.map((reason) => reason.code);
          assert.deepEqual({ id: vector.id, verdict: judged.verdict, codes }, { id: vector.id, verdict: vector.verdict, codes: vector.codes });
          assert.ok(judged.reasons.every((reason) => reason.message.en && reason.message.de && reason.message.en !== reason.message.de));
          const year = yearOf(habitat, days, station.at[1]);
          for (const span of judged.plantingDays) {
            const way = habitat.planting.find((entry) => entry.id === span.planting)!;
            assert.ok(days[span.from - 1]!.meanC >= way.meanC[0] && days[span.from - 1]!.meanC <= way.meanC[1]);
            if (way.stages) assert.ok(way.stages.includes(year.stageAt(span.from).stage));
          }
          return { id: vector.id, verdict: judged.verdict, codes };
        });
        for (const { extremeMinC, zone } of fx.zones) assert.equal(hardinessZoneOf(extremeMinC), zone);
        return { projection };
      },
    },
  },
});
