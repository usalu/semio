/** 🗺️ World outline: known land and sea points, the climate stations and the cleanliness of the rings, against shapely.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ./🐍️.py — the shapely oracle
 */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { LonLat, Station, WorldDocument } from "../../🧬️schema/🌍️climate/🟦️.ts";
import { inRing } from "../../🔨️modules/🌸️phenology/🌍️suitability/🟦️.ts";

type Ring = readonly LonLat[];
type Box = readonly [number, number, number, number];

const read = (path: string): any => JSON.parse(readFileSync(new URL(path, import.meta.url), "utf8"));
const fx = read("../../🧫️fixtures/🗺️world/🔣️.json");
const world = read("../../🗂️catalog/🗺️world/🔣️.json") as WorldDocument;
const stations = read("../../🗂️catalog/🌍️climate/🔣️.json").stations as Station[];

const boxOf = (ring: Ring): Box => [Math.min(...ring.map((p) => p[0])), Math.min(...ring.map((p) => p[1])), Math.max(...ring.map((p) => p[0])), Math.max(...ring.map((p) => p[1]))];
const apart = (a: Box, b: Box): boolean => a[2] < b[0] || b[2] < a[0] || a[3] < b[1] || b[3] < a[1];
const landBoxes = world.land.map(boxOf);
const lakeBoxes = world.lakes.map(boxOf);
const within = (rings: readonly Ring[], boxes: readonly Box[], [lon, lat]: LonLat): boolean => rings.some((ring, i) => lon >= boxes[i]![0] && lon <= boxes[i]![2] && lat >= boxes[i]![1] && lat <= boxes[i]![3] && inRing(ring, lon, lat));
const onLand = (point: LonLat): boolean => within(world.land, landBoxes, point) && !within(world.lakes, lakeBoxes, point);

const turn = (a: LonLat, b: LonLat, c: LonLat): number => Math.sign((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]));
const between = (a: LonLat, b: LonLat, c: LonLat): boolean => Math.min(a[0], b[0]) <= c[0] && c[0] <= Math.max(a[0], b[0]) && Math.min(a[1], b[1]) <= c[1] && c[1] <= Math.max(a[1], b[1]);

/** ✂️ Whether the segments `ab` and `cd` share a point. */
function touch(a: LonLat, b: LonLat, c: LonLat, d: LonLat): boolean {
  const [p, q, r, s] = [turn(a, b, c), turn(a, b, d), turn(c, d, a), turn(c, d, b)];
  if (p !== q && r !== s) return true;
  return (p === 0 && between(a, b, c)) || (q === 0 && between(a, b, d)) || (r === 0 && between(c, d, a)) || (s === 0 && between(c, d, b));
}

/** 🪢 Whether a ring crosses or touches itself anywhere but at the shared ends of neighbouring segments. */
function crosses(ring: Ring): boolean {
  const n = ring.length;
  for (let i = 0; i < n; i++) {
    const [a, b] = [ring[i]!, ring[(i + 1) % n]!];
    const [left, right] = [Math.min(a[0], b[0]), Math.max(a[0], b[0])];
    for (let j = i + 2; j < n; j++) {
      if (i === 0 && j === n - 1) continue;
      const [c, d] = [ring[j]!, ring[(j + 1) % n]!];
      if (Math.max(c[0], d[0]) < left || Math.min(c[0], d[0]) > right) continue;
      if (touch(a, b, c, d)) return true;
    }
  }
  return n < 3 || ring.some((p, i) => p[0] === ring[(i + 1) % n]![0] && p[1] === ring[(i + 1) % n]![1]);
}

/** 🤝 Whether the boundaries of two rings share a point. */
function boundariesTouch(first: Ring, second: Ring): boolean {
  for (let i = 0; i < first.length; i++) for (let j = 0; j < second.length; j++) if (touch(first[i]!, first[(i + 1) % first.length]!, second[j]!, second[(j + 1) % second.length]!)) return true;
  return false;
}

const meet = (first: Ring, second: Ring): boolean => boundariesTouch(first, second) || inRing(second, first[0]![0], first[0]![1]) || inRing(first, second[0]![0], second[0]![1]);

function meeting(rings: readonly Ring[], boxes: readonly Box[]): number[][] {
  const pairs: number[][] = [];
  for (let i = 0; i < rings.length; i++) for (let j = i + 1; j < rings.length; j++) if (!apart(boxes[i]!, boxes[j]!) && meet(rings[i]!, rings[j]!)) pairs.push([i, j]);
  return pairs;
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "known-points": {
      subject: () => {
        const projection = { land: (fx.points as { id: string; at: LonLat; land: boolean }[]).map((point) => onLand(point.at)) };
        assert.ok(fx.points.length >= 300);
        assert.deepEqual(projection, fx.expected, fx.points.filter((point: any, i: number) => projection.land[i] !== point.land).map((point: any) => point.id).join(" "));
        return { projection };
      },
    },
    "stations-on-land": {
      subject: () => {
        const projection = { inWater: stations.filter((station) => !onLand(station.at)).map((station) => station.id) };
        assert.deepEqual(projection, { inWater: [] });
        return { projection };
      },
    },
    rings: {
      subject: () => {
        const every = [...world.land, ...world.lakes];
        const projection = {
          landRings: world.land.length,
          lakes: world.lakes.length,
          points: every.reduce((sum, ring) => sum + ring.length, 0),
          crossing: every.flatMap((ring, i) => (crosses(ring) ? [i] : [])),
          landMeeting: meeting(world.land, landBoxes),
          lakesMeeting: meeting(world.lakes, lakeBoxes),
          lakesLeavingLand: world.lakes.flatMap((lake, i) => (within(world.land, landBoxes, lake[0]!) && !world.land.some((ring, k) => !apart(landBoxes[k]!, lakeBoxes[i]!) && boundariesTouch(ring, lake)) ? [] : [i])),
          offSheet: every.reduce((sum, ring) => sum + ring.filter(([lon, lat]) => !(lon >= -180 && lon <= 180 && lat >= -90 && lat <= 90 && Math.round(lon * 100) / 100 === lon && Math.round(lat * 100) / 100 === lat)).length, 0),
        };
        assert.deepEqual({ ...projection, landRings: 0, lakes: 0, points: 0 }, { landRings: 0, lakes: 0, points: 0, crossing: [], landMeeting: [], lakesMeeting: [], lakesLeavingLand: [], offSheet: 0 });
        assert.ok(projection.points >= fx.limits.pointsFrom && projection.points <= fx.limits.pointsTo, `${projection.points} points`);
        return { projection };
      },
    },
  },
});
