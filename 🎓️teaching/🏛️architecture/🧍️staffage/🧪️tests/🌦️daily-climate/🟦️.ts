/// <reference path="../🧰️support/suncalc.d.ts" />
/** 🌦️ Daily climate: interpolation against scipy, sun against suncalc, distances against d3-geo, shelters and snow.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ./🐍️.py — the scipy oracle
 */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { geoDistance } from "d3-geo";
import SunCalc from "suncalc";
import Ajv from "ajv";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Station } from "../../🧬️schema/🌍️climate/🟦️.ts";
import { MONTH_DAYS, NORMAL_WEATHER, clearBeamWM2, clearSkyWM2, climateAt, dailyClimate, dayLengthHours, distanceKm, environmentOf, noonAltitudeDeg } from "../../🔨️modules/🌍️climate/🟦️.ts";

const read = (path: string): any => JSON.parse(readFileSync(new URL(path, import.meta.url), "utf8"));
const fx = read("../../🧫️fixtures/🌦️daily-climate/🔣️.json");
const stations = read("../../🧫️fixtures/🌍️climate/🔣️.json").stations as Station[];
const station = (id: string): Station => stations.find((entry) => entry.id === id)!;
const round = (value: number, digits = 6): number => Math.round(value * 10 ** digits) / 10 ** digits + 0;
const KEYS = ["minC", "maxC", "rainMm"] as const;

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "daily-curve": {
      subject: () => {
        const curves: Record<string, Record<string, number[]>> = {};
        for (const id of fx.stations as string[]) {
          const days = dailyClimate(station(id).normals);
          curves[id] = {};
          for (const key of KEYS) {
            curves[id][key] = (fx.sampleDays as number[]).map((day) => round(days[day - 1]![key], 9));
            curves[id][key].forEach((value, i) => assert.ok(Math.abs(value - fx.expected.curves[id][key][i]) < fx.tolerances.curve, `${id} ${key} ${fx.sampleDays[i]}: ${value}`));
          }
        }
        return { projection: { curves } };
      },
    },
    "monthly-means": {
      subject: () => {
        const out: Record<string, Record<string, number[]>> = {};
        for (const id of fx.stations as string[]) {
          const { normals } = station(id);
          const days = dailyClimate(normals);
          out[id] = {};
          for (const [key, normal] of [["minC", "minC"], ["maxC", "maxC"], ["rainMm", "precipitationMm"]] as const) {
            let day = 0;
            out[id][normal] = MONTH_DAYS.map((length, month) => {
              let sum = 0;
              for (let k = 0; k < length; k++) sum += days[day++]![key];
              const value = key === "rainMm" ? sum : sum / length;
              assert.ok(Math.abs(value - normals[normal][month]!) < fx.tolerances.monthly, `${id} ${key} month ${month + 1}: ${value}`);
              return round(value, 4);
            });
            if (key === "rainMm") continue;
            const steps = days.map((now, i) => Math.abs(now[key] - days[(i + 364) % 365]![key]));
            assert.ok(steps[0]! <= Math.max(...steps.slice(1)) + 1e-9);
          }
        }
        return { projection: out };
      },
    },
    sun: {
      subject: () => {
        let worstHours = 0;
        let worstDeg = 0;
        for (const latitude of fx.sun.latitudes as number[])
          for (const day of fx.sun.days as number[]) {
            const times = SunCalc.getTimes(new Date(Date.UTC(fx.sun.year, 0, day, 12)), latitude, 0);
            worstHours = Math.max(worstHours, Math.abs(dayLengthHours(latitude, day) - (times.sunset.getTime() - times.sunrise.getTime()) / 3_600_000));
            worstDeg = Math.max(worstDeg, Math.abs(noonAltitudeDeg(latitude, day) - (SunCalc.getPosition(times.solarNoon, latitude, 0).altitude * 180) / Math.PI));
          }
        assert.ok(worstHours < fx.tolerances.dayLengthHours, `day length ${worstHours}`);
        assert.ok(worstDeg < fx.tolerances.altitudeDeg, `altitude ${worstDeg}`);
        return { projection: { within: true } };
      },
    },
    places: {
      subject: () => {
        for (const entry of stations) assert.equal(climateAt(stations, entry.at[0], entry.at[1], entry.elevationM), entry.normals);
        for (const a of stations)
          for (const b of stations) assert.ok(Math.abs(distanceKm(a.at[0], a.at[1], b.at[0], b.at[1]) - geoDistance([...a.at], [...b.at]) * 6371) < fx.tolerances.distanceKm);
        const home = station("zurich");
        const high = climateAt(stations, home.at[0], home.at[1], home.elevationM + 1000);
        high.minC.forEach((value, month) => assert.ok(Math.abs(value - home.normals.minC[month]! + 6.5) < 1e-9));
        const between = climateAt(stations, 8.6, 48.7, 400);
        assert.ok(between.maxC[6] > 20 && between.maxC[6] < 30 && between.extremeMinC < -8);
        return { projection: { stations: stations.length } };
      },
    },
    "selected-day-rain": {
      subject: () => {
        const { normals, at, elevationM } = station("moscow");
        const day = 15;
        const base = dailyClimate(normals, { ...NORMAL_WEATHER, rainShare: 0.5 });
        const dry = dailyClimate(normals, { ...NORMAL_WEATHER, rainShare: 0.5, rainMm: 0 }, day);
        const wet = dailyClimate(normals, { ...NORMAL_WEATHER, rainShare: 0.5, rainMm: 100 }, day);
        assert.equal(dry[day - 1]!.rainMm, 0);
        assert.equal(dry[day - 1]!.soilMm, 0);
        assert.equal(wet[day - 1]!.rainMm, 100);
        assert.equal(wet[day - 1]!.soilMm, 100);
        assert.ok(wet[day - 1]!.snowM > dry[day - 1]!.snowM);
        for (let i = 0; i < 365; i++) if (i !== day - 1) assert.deepEqual(wet[i], base[i]);
        assert.equal(dailyClimate(normals, { ...NORMAL_WEATHER, rainMm: 100, snowM: 0 }, day)[day - 1]!.snowM, 0);
        const place = { longitude: at[0], latitude: at[1], elevationM };
        assert.ok(environmentOf({ place, day, weather: { ...NORMAL_WEATHER, rainMm: 100 } }, normals).groundTempC! <= 0);
        return { projection: { rain: [day - 1, day, day + 1].map((d) => round(wet[d - 1]!.rainMm, 6)) } };
      },
    },
    "selected-day-weather": {
      subject: () => {
        const { normals, at, elevationM } = station("moscow");
        const weather = { ...NORMAL_WEATHER, cloud: 0, windMS: 0, snowM: 0 };
        const baseline = dailyClimate(normals);
        const selected = dailyClimate(normals, weather, 15);
        assert.deepEqual(dailyClimate(normals, weather), baseline);
        assert.deepEqual([selected[14]!.cloud, selected[14]!.windMS, selected[14]!.snowM], [0, 0, 0]);
        for (let i = 0; i < 365; i++) if (i !== 14) assert.deepEqual(selected[i], baseline[i]);
        const place = { longitude: at[0], latitude: at[1], elevationM };
        const environment = environmentOf({ place, day: 15, weather }, normals);
        assert.equal(environment.windMS, 0);
        assert.ok(environment.groundTempC! > environment.airTempC);
        return { projection: { selected: [selected[14]!.cloud, selected[14]!.windMS, selected[14]!.snowM], adjacent: [selected[15]!.cloud, selected[15]!.windMS, selected[15]!.snowM].map((value) => round(value, 6)) } };
      },
    },
    "station-catalog": {
      subject: () => {
        const catalog = read("../../🗂️catalog/🌍️climate/🔣️.json") as { stations: (Station & { reference: string })[]; references: { id: string }[] };
        const validate = new Ajv({ strict: false }).addSchema(read("../../🧬️schema/🔣️.json")).compile(read("../../🧬️schema/🌍️climate/🔣️.json"));
        const listed = new Set(catalog.references.map((entry) => entry.id));
        const [first, ...others] = catalog.stations;
        return {
          projection: {
            verdicts: [validate(catalog), validate({ ...catalog, stations: [{ ...first, extra: 1 }, ...others] })],
            unresolved: catalog.stations.filter((entry) => !listed.has(entry.reference)).map((entry) => entry.id),
            unordered: catalog.stations.filter((entry) => entry.normals.minC.some((min, month) => min > entry.normals.maxC[month]!)).map((entry) => entry.id),
            years: catalog.stations.map((entry) => {
              const days = dailyClimate(entry.normals);
              const mean = (key: "minC" | "maxC"): number => days.reduce((sum, day) => sum + day[key], 0) / days.length;
              return [entry.id, round(days.reduce((sum, day) => sum + day.rainMm, 0), 1), round(mean("minC"), 3), round(mean("maxC"), 3)];
            }),
          },
        };
      },
    },
    "shelter-and-snow": {
      subject: () => {
        const { normals, at, elevationM } = station("moscow");
        const open = dailyClimate(normals);
        const greenhouse = dailyClimate(normals, { ...NORMAL_WEATHER, shelter: "greenhouse" });
        const room = dailyClimate(normals, { ...NORMAL_WEATHER, shelter: "room" });
        assert.ok(greenhouse.every((day) => day.minC >= 5 && day.snowM === 0 && day.windMS === 0));
        assert.ok(room.every((day) => day.minC >= 18 && day.maxC <= 23 && day.humidity >= 0.4 && day.humidity <= 0.55 && day.rainMm === 0 && day.windMS === 0 && day.snowM === 0));
        assert.ok(open[14]!.snowM > 0.02 && open[196]!.snowM === 0);
        assert.ok(dailyClimate(station("singapore").normals).every((day) => day.snowM === 0));
        const place = { longitude: at[0], latitude: at[1], elevationM };
        const winter = environmentOf({ place, day: 15, weather: NORMAL_WEATHER }, normals);
        const summer = environmentOf({ place, day: 197, weather: { ...NORMAL_WEATHER, snowM: 0 } }, normals);
        assert.ok(winter.airTempC < 0 && winter.groundTempC! <= 0 && summer.airTempC > 18 && summer.solarWM2 > winter.solarWM2);
        assert.ok(winter.pressurePa < 101325 && winter.diffuseFraction >= 0 && winter.diffuseFraction <= 1);
        for (const latitude of [0, 47, 66, 80])
          for (const day of [15, 80, 172, 355])
            for (const cloud of [0, 0.5, 1]) {
              const { solarWM2, diffuseFraction } = environmentOf({ place: { ...place, latitude }, day, weather: { ...NORMAL_WEATHER, cloud } }, normals);
              const altitude = noonAltitudeDeg(latitude, day);
              const global = clearSkyWM2(altitude) * (1 - 0.75 * cloud ** 3.4);
              const beam = solarWM2 * (1 - diffuseFraction);
              const horizontal = solarWM2 * diffuseFraction + beam * Math.sin((Math.max(0, altitude) * Math.PI) / 180);
              assert.ok(beam <= clearBeamWM2(altitude) + 1e-9 && solarWM2 <= 1361);
              if (beam < clearBeamWM2(altitude) - 1e-9) assert.ok(Math.abs(horizontal - global) < 1e-6, `${latitude} ${day} ${cloud}: ${horizontal} ${global}`);
              else assert.ok(horizontal <= global + 1e-9);
            }
        const watered = dailyClimate(normals, { ...NORMAL_WEATHER, irrigated: true });
        assert.ok(watered.every((now, i) => now.rainMm === open[i]!.rainMm && now.soilMm === 100));
        assert.ok(open.every((now) => now.soilMm === now.rainMm));
        assert.ok([...room, ...greenhouse].every((now) => now.rainMm === 0 && now.soilMm === 100));
        return { projection: { checked: true } };
      },
    },
  },
});
