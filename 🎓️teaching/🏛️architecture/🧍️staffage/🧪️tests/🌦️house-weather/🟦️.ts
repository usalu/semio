/** 🌦️ Checks the house's site weather against the authored reference cases. */
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import Ajv from "ajv";
import Ajv2020 from "ajv/dist/2020";
import { Box3, Vector3 } from "three";
import { withHouseLandscape } from "../../🔨️modules/🗂️catalog/🏠️house/🏞️landscape/🟦️.ts";
import { houseSceneAppearance } from "../../🔨️modules/🗂️catalog/🏠️house/🌳️context/🏞️scene/🟦️.ts";
import { houseContextTag, houseFinish, houseGardenSeason, outdoorActivity, withHouseContext } from "../../🔨️modules/🗂️catalog/🏠️house/🌳️context/🟦️.ts";
import { houseExteriorWeather, houseWeather } from "../../🔨️modules/🗂️catalog/🏠️house/🌦️weather/🟦️.ts";

import { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles } from "../../🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { seasonOf, splitSeasonFlags } from "../../🔨️modules/📤️export/🎬️cli/🍂️season/🟦️.ts";

import { getHouseSite } from "../../🔨️modules/🗂️catalog/🏠️house/🌍️context/🟦️.ts";
import { civilInstant } from "../../🔨️modules/🌍️climate/☀️solar/🟦️.ts";
import { climateOrdinal } from "../../🔨️modules/🌍️climate/📅️calendar/🟦️.ts";

import { houseSeasonLabel, readConditions, writeConditions } from "../../🎯️targets/⚛️react/🔨️modules/🌍️conditions/🟦️.ts";

import { dailyClimate, environmentOf } from "../../🔨️modules/🌍️climate/🟦️.ts";
import { houseWeatherNormals } from "../../🔨️modules/🗂️catalog/🏠️house/🌦️weather/🌍️normals/🟦️.ts";
import climateSchema from "../../🧬️schema/🌍️climate/🔣️.json";
import normalsData from "../../🔨️modules/🗂️catalog/🏠️house/🌦️weather/🔣️normals.json";
import normalsSchema from "../../🔨️modules/🗂️catalog/🏠️house/🌦️weather/🧬️schema/🔣️normals.schema.json";
import siteProfiles from "../../🔨️modules/🗂️catalog/🏠️house/🌍️context/🔣️.json";

const cases = [
  { month: 1, overrides: { rainShare: 1 }, day: { snowM: 0.12, windMS: 2 }, expected: ["snow", "snow"] },
  { month: 7, overrides: { rainShare: 1 }, day: { snowM: 0, windMS: 14 }, expected: ["clear", "sheltered"] },
  { month: 7, overrides: { rainShare: 1 }, day: { snowM: 0, windMS: 2 }, expected: ["clear", "play"] },
  { month: 7, overrides: { rainShare: 1, snowM: 0, windMS: 0 }, day: { snowM: 0.12, windMS: 14 }, expected: ["clear", "play"] },
  { month: 7, overrides: { rainShare: 2 }, day: { snowM: 0, windMS: 2, rainMm: 0 }, expected: ["clear", "play"] },
  { month: 7, overrides: { rainShare: 1 }, day: { snowM: 0, windMS: 2, rainMm: 3 }, expected: ["damp", "play"] },
  { month: 7, overrides: { rainShare: 0.75 }, day: { snowM: 0, windMS: 2, rainMm: 10 }, expected: ["damp", "sheltered"] },
  { month: 7, overrides: { rainShare: 1.6 }, day: undefined, expected: ["damp", "sheltered"] },
] as const;

const expected = cases.map((entry) => entry.expected);
const dailyRainExpected = [["clear", "play"], ["damp", "sheltered"], "0", ["site-2028-07-21-h12-clear", "site-2028-07-21-h12-damp"]];
const siteTags = ["site-d1-snow", "site-d1-damp", "site-d1-snow", "site-d1-clear"];
const ajv = new Ajv2020();

const civilSamples = [
  { date: "2028-06-21", month: 6, hour: 0 },
  { date: "2028-06-21", month: 6, hour: 12 },
  { date: "2028-06-21", month: 6, hour: 20 },
  { date: "2028-12-21", month: 12, hour: 7 },
  { date: "2028-12-21", month: 12, hour: 12 },
] as const;


export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "house-climate-reference": {
      subject: async () => {
        const ajv = new Ajv2020();
        assert.ok(ajv.validate(normalsSchema, normalsData), JSON.stringify(ajv.errors));
        assert.deepEqual(Object.keys(normalsData.sites).sort(), Object.keys(siteProfiles).sort());
        const projection = Object.entries(normalsData.sites).map(([id, ref]) => {
          const site = getHouseSite(id), local = houseWeatherNormals(id);
          assert.ok(site && local);
          assert.deepEqual(ref.at, [site.longitude, site.latitude]);
          const deltaC = 0.0065 * (ref.sourceElevationM - site.elevationM);
          assert.ok(local.minC.every((min, index) => min < local.maxC[index]! && Math.abs(min - ref.normals.minC[index]! - deltaC) < 1e-10));
          assert.ok(local.maxC.every((max, index) => Math.abs(max - ref.normals.maxC[index]! - deltaC) < 1e-10));
          assert.deepEqual(local.windMS, ref.normals.windMS);
          assert.deepEqual(local.precipitationMm, ref.normals.precipitationMm);
          assert.deepEqual(local.relativeHumidity, ref.normals.relativeHumidity);
          assert.deepEqual(local.cloud, ref.normals.cloud);
          return [id, true];
        });
        const lavaux = getHouseSite("hillside-badminton-house")!;
        const defaultWeather = houseExteriorWeather(undefined);
        const defaultDays = dailyClimate(houseWeatherNormals("hillside-badminton-house")!, defaultWeather);
        assert.equal(houseSceneAppearance(lavaux, { year: 2026, month: 1, day: 1, hour: 12 }, defaultWeather, { normal: defaultDays, actual: defaultDays }).finish, "damp");
        const id = "slope-cantilever-house";
        const { loaded: [house] } = await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT, undefined, new Set([id]));
        assert.ok(house);
        const weather = { anomalyK: 0, rainShare: 1, irrigated: false, shelter: "open" } as const;
        const result = await seasonOf(DEFAULT_CATALOG_ROOT, house, { ...weather, place: "site", day: 196 });
        assert.equal(result.environment.windMS, dailyClimate(houseWeatherNormals(id)!, weather)[195]!.windMS);
        return { projection };
      },
      oracle: () => ({ projection: Object.keys(normalsData.sites).map((id) => [id, true]) }),
    },
    "house-weather": {
      subject: () => {
        const projection = cases.map(({ month, overrides, day }) => {
          const weather = houseWeather(overrides, day);
          return [houseFinish(weather), outdoorActivity(month, 12, weather)];
        });
        assert.ok(ajv.validate({ const: expected }, projection), JSON.stringify(ajv.errors));
        return { projection };
      },
      oracle: () => ({ projection: expected }),
    },
    "house-daily-rain": {
      subject: async () => {
        const wetNormal = { snowM: 0, windMS: 2, rainMm: 12 };
        const dryNormal = { ...wetNormal, rainMm: 0 };
        const dry = houseWeather({ rainShare: 1, rainMm: 0 }, wetNormal);
        const wet = houseWeather({ rainShare: 0, rainMm: 12 }, dryNormal);
        const params = new URLSearchParams("at=41.15,-7.65,295&date=2028-07-21&hour=12&rain=0&rainmm=0");
        const conditions = readConditions((key) => params.get(key));
        assert.ok(conditions);
        const weatherSchema = new Ajv().compile({ ...climateSchema.$defs.Weather, $defs: { Shelter: climateSchema.$defs.Shelter } });
        assert.ok(weatherSchema(conditions.weather), JSON.stringify(weatherSchema.errors));
        assert.equal(weatherSchema({ ...conditions.weather, rainMm: -1 }), false);
        assert.equal(weatherSchema({ ...conditions.weather, rainMm: 501 }), false);
        const persisted = new URLSearchParams();
        writeConditions(conditions, (key, value) => persisted.set(key, value));
        assert.deepEqual(readConditions((key) => persisted.get(key)), conditions);
        assert.equal(persisted.get("rain"), "0");
        const { loaded: [house] } = await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT, undefined, new Set(["slope-cantilever-house"]));
        assert.ok(house);
        const exports = await Promise.all([0, 12].map(async (rain) => {
          const { rest, season } = splitSeasonFlags(["--season-place", "site", "--season-date", "2028-07-21", "--season-hour", "12", "--season-rain", "0", "--season-rain-mm", String(rain), "--season-wind", "2", "--season-snow", "0"]);
          assert.ok(season);
          assert.deepEqual(rest, []);
          assert.equal(season.rainMm, rain);
          return seasonOf(DEFAULT_CATALOG_ROOT, house, season);
        }));
        const [dryExport, wetExport] = exports;
        assert.ok(dryExport && wetExport);
        assert.notDeepEqual(dryExport.asset.materials, wetExport.asset.materials);
        const tree = (asset: typeof dryExport.asset) => {
          const detail = asset.volumes["50"];
          assert.equal(detail.status, "authored");
          return detail.body.filter((solid) => solid.id.startsWith("garden-tree-"));
        };
        assert.ok(tree(dryExport.asset).length > 0);
        assert.deepEqual(tree(dryExport.asset), tree(wetExport.asset));
        const winter = { place: "site", day: 1, anomalyK: -10, rainShare: 0, irrigated: false, shelter: "open" } as const;
        const [drySnow, wetSnow] = await Promise.all([0, 100].map((rainMm) => seasonOf(DEFAULT_CATALOG_ROOT, house, { ...winter, rainMm })));
        assert.ok(drySnow && wetSnow);
        assert.ok(drySnow.tag.endsWith("-clear"));
        assert.ok(wetSnow.tag.endsWith("-snow"));
        const projection = [
          [houseFinish(dry), outdoorActivity(7, 12, dry)],
          [houseFinish(wet), outdoorActivity(7, 12, wet)],
          persisted.get("rainmm"),
          exports.map((output) => output.tag),
        ];
        assert.ok(ajv.validate({ const: dailyRainExpected }, projection), JSON.stringify(ajv.errors));
        return { projection };
      },
      oracle: () => ({ projection: dailyRainExpected }),
    },
    "house-garden-calendar": {
      subject: async () => {
        const id = "hillside-badminton-house";
        const site = getHouseSite(id);
        const { loaded: [house] } = await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT, undefined, new Set([id]));
        assert.ok(site && house);
        const samples = [1, 21].map((day) => {
          const garden = houseGardenSeason(site, climateOrdinal({ month: 3, day }));
          const asset = withHouseContext(house.asset, 3, "sheltered", "clear", garden);
          const volume = asset.volumes["50"];
          const representation = asset.representations["500"];
          assert.equal(volume.status, "authored");
          assert.equal(representation.status, "authored");
          const canopy = representation.drawings?.find((drawing) => drawing.kind === "site-plan")?.geometry.find(({ id }) => id === "garden-tree-0");
          assert.ok(canopy?.kind === "poly");
          const width = Math.max(...canopy.points.map(([x]) => x)) - Math.min(...canopy.points.map(([x]) => x));
          const bounds = new Box3().setFromPoints(canopy.points.map(([x, z]) => new Vector3(x, 0, z)));
          assert.equal(width, bounds.getSize(new Vector3()).x);
          const landscape = withHouseLandscape(asset).asset;
          const regionalLeaf = landscape.materials.find((material) => material.id === "landscape-leaf")?.colour;
          assert.equal(regionalLeaf, garden.plants.get("tree")?.color);
          assert.ok(houseContextTag(landscape).endsWith("-landscape"));
          const crowns = volume.body.filter((solid) => solid.kind === "ellipsoid" && solid.id.startsWith("garden-tree-0-crown-"));
          const crownVolume = crowns.reduce((sum, solid) => solid.kind === "ellipsoid" ? sum + solid.radii.reduce((mass, radius) => mass * radius, 4 * Math.PI / 3) : sum, 0);
          const key = houseContextTag(asset);
          assert.equal(key, houseContextTag(withHouseContext(house.asset, 3, "sheltered", "clear", garden)));
          return { width, crownVolume, key, regionalLeaf };
        });
        const [early, late] = samples;
        assert.ok(early && late);
        return { projection: [late.crownVolume > early.crownVolume, late.width > early.width, early.key !== late.key, early.regionalLeaf !== late.regionalLeaf] };
      },
      oracle: () => ({ projection: [true, true, true, true] }),
    },
    "house-calendar-metadata": {
      subject: async () => {
        const { loaded: [house] } = await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT, undefined, new Set(["slope-cantilever-house"]));
        assert.ok(house);
        const site = getHouseSite(house.asset.id);
        const chosen = splitSeasonFlags(["--season-place", "site", "--season-date", "2028-06-21", "--season-hour", "12"]).season;
        assert.ok(site && chosen?.calendar);
        const browser = houseSeasonLabel(chosen.calendar, site);
        const exported = await seasonOf(DEFAULT_CATALOG_ROOT, house, chosen);
        assert.ok(browser.text.en.includes(site.region.en));
        assert.ok(browser.text.de.includes(site.region.de));
        return { projection: [browser.tag, exported.tag.replace(/-(clear|damp|snow)$/, "")] };
      },
      oracle: () => ({ projection: ["site-2028-06-21-h12", "site-2028-06-21-h12"] }),
    },
    "house-weather-calendar": {
      subject: async () => {
        const ids = new Set(Object.keys(siteProfiles));
        const { loaded } = await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT, undefined, ids);
        assert.deepEqual(new Set(loaded.map(({ asset }) => asset.id)), ids);
        const projection = [];
        for (const [id, site] of Object.entries(siteProfiles)) {
          const house = loaded.find(({ asset }) => asset.id === id);
          assert.ok(house, id);
          let summerMidnight: number | undefined;
          for (const { date, month, hour } of civilSamples) {
            const { season } = splitSeasonFlags(["--season-place", "site", "--season-date", date, "--season-hour", String(hour), "--season-rain-mm", "0", "--season-wind", "2", "--season-snow", "0"]);
            assert.ok(season?.calendar);
            const result = await seasonOf(DEFAULT_CATALOG_ROOT, house, season);
            if (month === 6 && hour === 0) summerMidnight = result.environment.airTempC;
            if (month === 6 && hour === 12) {
              assert.ok(summerMidnight !== undefined);
              assert.ok(result.environment.airTempC > summerMidnight, id);
            }
            const view = result.asset.representations["500"];
            assert.equal(view.status, "authored");
            const drawing = view.drawings?.find((drawing) => drawing.kind === "site-plan");
            assert.ok(drawing);
            assert.ok(result.tag.startsWith("site-" + date + "-h" + String(hour).padStart(2, "0")), id);
            const local = civilInstant({ ...season.calendar, minute: 0 }, site.timeZone);
            assert.ok(local, id);
            const visitor = drawing.geometry.some(({ id: shape }) => shape.startsWith("visitor-"));
            projection.push([id, local.toISOString(), visitor, result.environment.solarWM2 > 0]);
          }
        }
        assert.throws(() => splitSeasonFlags(["--season-place", "site", "--season-date", "2027-02-29"]));
        assert.throws(() => splitSeasonFlags(["--season-place", "site", "--season-day", "172", "--season-hour", "12"]));
        return { projection };
      },
      oracle: () => {
        const sun = createRequire(import.meta.url)("suncalc") as { getPosition(date: Date, latitude: number, longitude: number): { altitude: number } };
        return {
          projection: Object.entries(siteProfiles).flatMap(([id, site]) => civilSamples.map(({ month, hour }) => {
            const western = site.timeZone === "Europe/Lisbon" || site.timeZone === "Europe/Dublin";
            const offset = (western ? 0 : 1) + (month === 6 ? 1 : 0);
            const utc = new Date(Date.UTC(2028, month - 1, 21, hour - offset));
            const daylight = sun.getPosition(utc, site.latitude, site.longitude).altitude > 0;
            return [id, utc.toISOString(), daylight && hour >= 7 && hour < 21, daylight];
          })),
        };
      },
    },
    "house-weather-export": {
      subject: async () => {
        const id = "hillside-badminton-house";
        const { loaded: [house] } = await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT, undefined, new Set([id]));
        assert.ok(house);
        const request = { place: "site", day: 1, anomalyK: -3, rainShare: 1, irrigated: false, shelter: "open" } as const;
        const winter = await seasonOf(DEFAULT_CATALOG_ROOT, house, request);
        const damp = await seasonOf(DEFAULT_CATALOG_ROOT, house, { ...request, snowM: 0 });
        const room = await seasonOf(DEFAULT_CATALOG_ROOT, house, { ...request, shelter: "room" });
        const clear = await seasonOf(DEFAULT_CATALOG_ROOT, house, { ...request, snowM: 0, rainShare: 0 });
        assert.deepEqual(room.environment, winter.environment);
        const site = getHouseSite(id)!;
        const normals = houseWeatherNormals(id)!;
        const genericRoom = environmentOf({ place: site, day: request.day, weather: { ...request, shelter: "room" } }, normals);
        assert.ok(genericRoom.airTempC > winter.environment.airTempC + 10);
        assert.notDeepEqual(winter.asset.materials, damp.asset.materials);
        assert.notDeepEqual(damp.asset.materials, clear.asset.materials);
        const projection = [winter.tag, damp.tag, room.tag, clear.tag];
        assert.ok(ajv.validate({ const: siteTags }, projection), JSON.stringify(ajv.errors));
        return { projection };
      },
      oracle: () => ({ projection: siteTags }),
    },
  },
});
