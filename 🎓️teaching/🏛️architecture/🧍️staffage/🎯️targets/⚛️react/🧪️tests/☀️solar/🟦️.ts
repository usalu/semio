/** ☀️ Solar calculations against the NREL SPA published reference and civil-time transitions.
 * @see https://midcdmz.nrel.gov/spa/ */
import { describe, expect, it } from "vitest";
import { createRequire } from "node:module";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { sceneOf } from "../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🖥️viewer/🧱️scene/🟦️.ts";
import { frameOf } from "../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🖥️viewer/🎞️frame/🟦️.ts";
import { SoftwareBackend } from "../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🖥️viewer/🖼️software/🟦️.ts";
import { getHouseSite } from "../../../../🔨️modules/🗂️catalog/🏠️house/🌍️context/🟦️.ts";
import { VIEWS } from "@teaching/staffage";
import { civilInstant, houseLighting, solarPosition } from "../../../../🔨️modules/🌍️climate/☀️solar/🟦️.ts";
import { readConditions, writeConditions, NORMAL_WEATHER } from "../../🔨️modules/🌍️conditions/🟦️.ts";
import { LiveConditions } from "../../🔨️modules/🌍️conditions/📡️live/🟦️.ts";
import { ArchiveStore, memoryStorage } from "../../🔨️modules/💾️persistence/🟦️.ts";

describe("site solar position", () => {
  it("agrees with the NREL SPA reference within a tenth of a degree", () => {
    const sun = solarPosition(new Date("2003-10-17T19:30:30Z"), 39.742476, -105.1786);
    expect(Math.abs(sun.elevation - 39.88)).toBeLessThan(0.1);
    expect(Math.abs(sun.azimuth - 194.34)).toBeLessThan(0.1);
    expect(Math.hypot(...sun.direction)).toBeCloseTo(1, 10);
  });
  it("agrees with the independent SunCalc implementation", () => {
    const oracle = createRequire(import.meta.url)("suncalc") as { getPosition(date: Date, latitude: number, longitude: number): { altitude: number; azimuth: number } };
    for (const [date, latitude, longitude] of [["2003-10-17T19:30:30Z", 39.742476, -105.1786], ["2026-06-21T12:00:00Z", 47.4, 8.5]] as const) {
      const instant = new Date(date), own = solarPosition(instant, latitude, longitude), reference = oracle.getPosition(instant, latitude, longitude);
      expect(Math.abs(own.elevation - reference.altitude * 180 / Math.PI)).toBeLessThan(0.5);
      expect(Math.abs(own.azimuth - (reference.azimuth * 180 / Math.PI + 180) % 360)).toBeLessThan(0.5);
    }
  });
  it("matches SunCalc at all house sites across the equinoxes and solstices", () => {
    const oracle = createRequire(import.meta.url)("suncalc") as { getPosition(date: Date, latitude: number, longitude: number): { altitude: number; azimuth: number } };
    const catalog = JSON.parse(readFileSync(new URL("../../../../🔨️modules/🗂️catalog/🏠️house/🌍️context/🔣️.json", import.meta.url), "utf8")) as Record<string, unknown>;
    for (const id of Object.keys(catalog)) {
      const { latitude, longitude, timeZone } = getHouseSite(id)!;
      const formatter = new Intl.DateTimeFormat("en-GB", { timeZone, hourCycle: "h23", year: "numeric", month: "2-digit", day: "2-digit", hour: "2-digit", minute: "2-digit" });
      for (const [month, day] of [[3, 20], [6, 21], [9, 22], [12, 21]] as const) {
        for (const hour of [6, 12, 18]) {
          const clock = { year: 2026, month, day, hour, minute: 0 };
          const instant = civilInstant(clock, timeZone);
          expect(instant).not.toBeNull();
          expect(Object.fromEntries(formatter.formatToParts(instant!).filter((part) => part.type !== "literal").map((part) => [part.type, Number(part.value)]))).toEqual(clock);
          const own = solarPosition(instant!, latitude, longitude);
          const reference = oracle.getPosition(instant!, latitude, longitude);
          const degrees = 180 / Math.PI;
          expect(Math.abs(own.elevation - reference.altitude * degrees)).toBeLessThan(0.5);
          expect(Math.abs(((own.azimuth - reference.azimuth * degrees + 360) % 360) - 180)).toBeLessThan(0.5);
        }
      }
    }
  });
  it("round trips a leap day and hour with the weather in one conditions address", () => {
    const query = new URLSearchParams("at=47,8,400&day=59&date=2028-02-29&hour=2&cl=80");
    const conditions = readConditions((key) => query.get(key));
    expect(conditions?.calendar).toEqual({ year: 2028, month: 2, day: 29, hour: 2 });
    const written = new URLSearchParams();
    writeConditions(conditions, (key, value) => written.set(key, value));
    expect(readConditions((key) => written.get(key))).toEqual(conditions);
    expect(readConditions((key) => new URLSearchParams("at=47,8,400&day=60&date=2027-02-29&hour=25").get(key))?.calendar).toBeUndefined();
  });
  it("keeps the calendar in step when the shared year strip changes the ordinal day", () => {
    const store = new ArchiveStore(memoryStorage(), VIEWS);
    const live = new LiveConditions(store);
    const original = { place: { latitude: 47, longitude: 8, elevationM: 400 }, day: 59, weather: NORMAL_WEATHER, calendar: { year: 2028, month: 2, day: 29, hour: 7 } };
    live.set(original);
    live.set({ ...original, day: 60 });
    expect(live.get()?.calendar).toEqual({ year: 2028, month: 3, day: 1, hour: 7 });
    live.settle();
  });
  it("reduces direct light as clouds thicken and extinguishes it at night", () => {
    const day = solarPosition(new Date("2026-06-21T12:00:00Z"), 47.4, 8.5);
    const night = solarPosition(new Date("2026-06-21T00:00:00Z"), 47.4, 8.5);
    const clear = houseLighting(day, 0), cloudy = houseLighting(day, 1), dark = houseLighting(night, 0);
    expect(clear.intensity).toBeGreaterThan(cloudy.intensity);
    expect(clear.shadows).toBe(true);
    expect(cloudy.shadows).toBe(false);
    expect(dark.intensity).toBe(0);
    expect(dark.shadows).toBe(false);
    const twilight = houseLighting({ elevation: -1, direction: [0, -0.017, -0.999] }, 0);
    expect(twilight.intensity).toBe(0);
    expect(twilight.shadows).toBe(false);
    expect(twilight.ambient).toBeGreaterThan(dark.ambient);
    expect(houseLighting(null, 0)).toEqual({ mode: "world", direction: [0, 1, 0], intensity: 0, ambient: 0.15, shadows: false });
  });
  it("drives the software renderer from the house site, time and clouds", () => {
    const viewer = resolve(import.meta.dirname, "../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🖥️viewer");
    const rig = JSON.parse(readFileSync(resolve(viewer, "🧫️fixtures/🧱️rig/🔣️.json"), "utf8")).document;
    const camera = JSON.parse(readFileSync(resolve(viewer, "🧫️fixtures/🖼️raster/🔣️.json"), "utf8")).images[0].camera;
    const site = getHouseSite("slope-cantilever-house")!;
    const scene = sceneOf(rig);
    const backend = new SoftwareBackend(32, 32);
    backend.load(scene);
    const render = (hour: number, cloud: number) => {
      const instant = civilInstant({ year: 2028, month: 6, day: 21, hour, minute: 0 }, site.timeZone)!;
      const lighting = houseLighting(solarPosition(instant, site.latitude, site.longitude, site.northAzimuth), cloud);
      const frame = frameOf(scene, { camera, aspect: 1, pose: "bent", lighting });
      expect(frame.light.shadows).toBe(lighting.shadows);
      for (let i = 0; i < 3; i++) expect(frame.light.direction[i]).toBeCloseTo(lighting.direction[i]!, 6);
      backend.render(frame, { background: [0, 0, 0, 1] });
      return Uint8Array.from(backend.pixels);
    };
    const noon = render(12, 0), cloudy = render(12, 1), night = render(0, 0);
    const changed = (a: Uint8Array, b: Uint8Array) => a.reduce((n, value, i) => n + (value !== b[i] ? 1 : 0), 0);
    expect(changed(noon, cloudy)).toBeGreaterThan(20);
    expect(changed(noon, night)).toBeGreaterThan(20);
  });
  it("resolves IANA daylight-saving gaps and overlaps", () => {
    expect(civilInstant({ year: 2026, month: 3, day: 29, hour: 2, minute: 0 }, "Europe/Zurich")).toBeNull();
    expect(civilInstant({ year: 2026, month: 10, day: 25, hour: 2, minute: 0 }, "Europe/Zurich")?.toISOString()).toBe("2026-10-25T00:00:00.000Z");
  });
});
