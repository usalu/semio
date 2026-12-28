/** 🔺️ Subject of the polygon union: the owned `unionPolygons` is built on the agave leaf profiles that returned no ring, slivers, coincident edges, bead masses and degenerate input, held against the independent library polygon-clipping, while shapely (🐍️.py) is the oracle that must answer alike.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🔺️polygon-union/🔣️.json — the profiles
 */
import { readFileSync } from "node:fs";
import polygonClipping from "polygon-clipping";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { coveredArea, ringArea, unionPolygons } from "../../🔨️modules/🔺️polygon/🟦️.ts";

type Ring = [number, number][];
type Vectors = { tolerance: { relativeArea: number }; cases: { name: string; polygons: Ring[] }[]; slivers: { name: string; rings: number; polygons: Ring[] }[]; unclosed: { name: string; polygons: Ring[] }[]; strokes: { name: string; polygons: Ring[] }[] };
type Item = { name: string; polygons: Ring[]; rings?: number; clipping: "none" | "relative" | "sliver" };

const vectors = JSON.parse(readFileSync(new URL("../../🧫️fixtures/🔺️polygon-union/🔣️.json", import.meta.url), "utf8")) as Vectors;
const points = (polygons: Ring[]) => polygons.map((ring) => ring.map(([x, y]) => ({ x, y })));
const significant = (value: number, digits: number): number => (value < 1e-6 ? 0 : Number(value.toPrecision(digits)));
const areaOf = (union: { x: number; y: number }[][]): number => union.reduce((sum, ring) => sum + ringArea(ring), 0);

const caseItems = (indices: number[]): Item[] => indices.map((index) => ({ name: vectors.cases[index]!.name, polygons: vectors.cases[index]!.polygons, clipping: "relative" }));
const sliverItems = (indices: number[]): Item[] => indices.map((index) => ({ name: vectors.slivers[index]!.name, polygons: vectors.slivers[index]!.polygons, rings: vectors.slivers[index]!.rings, clipping: "sliver" }));

const GROUPS: Record<string, { items: Item[] }> = {
  "agave-profiles": { items: caseItems([0, 1, 2, 6, 7, 8]) },
  "frost-sag-leaf": { items: caseItems([3]) },
  "thin-slivers": { items: sliverItems([0, 1, 2]) },
  "nanometre-coincident-edges": { items: sliverItems([3, 4, 5, 6]) },
  "non-parallel-overlaps": { items: sliverItems([7, 8, 9, 10]) },
  "micrometre-resolution": { items: sliverItems([11, 12, 13, 14, 15, 16]) },
  "fine-detail": { items: caseItems([9, 10, 11]) },
  "near-vertical-prisms": { items: [...caseItems([4, 5]), ...sliverItems([17])] },
};

function clippingArea(polygons: Ring[]): number {
  const [first, ...rest] = polygons.map((ring) => [ring] as Ring[]);
  const reference = polygonClipping.union(first!, ...rest);
  return reference.reduce((sum, polygon) => sum + polygon.reduce((inner, ring, k) => inner + (k === 0 ? 1 : -1) * Math.abs(ringArea(ring.slice(0, -1).map(([x, y]) => ({ x: x!, y: y! })))), 0), 0);
}

function judge(item: Item): { rings: number; area: number } {
  const union = unionPolygons(points(item.polygons));
  const area = areaOf(union);
  if (item.clipping !== "sliver" && union.length === 0) throw new Error(`${item.name}: the union is empty`);
  if (item.rings !== undefined && union.length !== item.rings) throw new Error(`${item.name}: ${union.length} rings, the vector says ${item.rings}`);
  const expected = clippingArea(item.polygons);
  const floor = item.clipping === "sliver" ? 1e-8 : 0;
  if (Math.abs(area - expected) > Math.max(vectors.tolerance.relativeArea * expected, floor)) throw new Error(`${item.name}: area ${area} differs from polygon-clipping ${expected}`);
  return { rings: item.rings ?? union.length, area: significant(area, 5) };
}

const group = (id: string) => ({ subject: () => ({ projection: GROUPS[id]!.items.map((item) => judge(item)) }) });

/** 🫧️ A mass of overlapping ellipsoids as the loft of a foliage mass draws it: every ellipsoid is a bead of parallel elliptic sections `step` degrees apart across a tilted view, the body between two sections is the convex hull of their two rings, and the mass is the union of all bodies. Deterministic (a linear congruential generator), so the vectors are the same on every machine. */
function beadMass(step: number, seed: number, ellipsoids: number): Ring[] {
  let state = seed;
  const random = (): number => (state = (state * 1664525 + 1013904223) % 4294967296) / 4294967296;
  const [tilt, turn] = [random() * 90, random() * 180].map((degrees) => (degrees * Math.PI) / 180) as [number, number];
  const bodies: Ring[] = [];
  const hull = (input: Ring): Ring => {
    const sorted = [...input].sort((a, b) => a[0] - b[0] || a[1] - b[1]);
    const cross = (o: [number, number], a: [number, number], b: [number, number]) => (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
    const build = (list: Ring) => { const out: Ring = []; for (const p of list) { while (out.length >= 2 && cross(out.at(-2)!, out.at(-1)!, p) <= 0) out.pop(); out.push(p); } out.pop(); return out; };
    return [...build(sorted), ...build([...sorted].reverse())];
  };
  for (let k = 0; k < ellipsoids; k++) {
    const [rx, ry, rz] = [0.1 + random() * 0.4, 0.1 + random() * 0.4, 0.1 + random() * 0.4];
    const centre = [(random() - 0.5) * 0.8, (random() - 0.5) * 0.8, (random() - 0.5) * 0.8] as const;
    const rings: Ring[] = [];
    for (let latitude = -90 + step; latitude < 90 - 1e-9; latitude += step) {
      const a = (latitude * Math.PI) / 180;
      rings.push(Array.from({ length: 48 }, (_, i): [number, number] => {
        const t = (2 * Math.PI * i) / 48;
        const [x, y, z] = [rz * Math.sin(a) + centre[0], ry * Math.cos(a) * Math.sin(t) + centre[1], rx * Math.cos(a) * Math.cos(t) + centre[2]];
        const [x2, z2] = [x * Math.cos(turn) - z * Math.sin(turn), x * Math.sin(turn) + z * Math.cos(turn)];
        return [x2, y * Math.cos(tilt) - z2 * Math.sin(tilt)];
      }));
    }
    for (let i = 0; i + 1 < rings.length; i++) bodies.push(hull([...rings[i]!, ...rings[i + 1]!]));
  }
  return bodies;
}

const masses = [4, 2, 13].flatMap((step) => [1, 2, 3, 4, 5, 6, 7, 8].map((seed) => ({ name: `${step} degrees, seed ${seed}`, step, polygons: beadMass(step, seed * 7919, 2 + (seed % 6)) })));

/** 🎲️ Seeded degenerate unions: rectangles of one turned strip with shared, overlapping and nearly collinear edges, fans of hair-thin triangles whose apexes nearly meet, and triangles of a coarse lattice (shared corners, corners on edges, repeated edges). Every coordinate may be off by up to half a micrometre. */
function degenerate(seed: number): Ring[] {
  let state = seed * 7919;
  const random = (): number => (state = (state * 1664525 + 1013904223) % 4294967296) / 4294967296;
  const below = (count: number): number => Math.floor(random() * count);
  const off = (): number => [0, 0, 0, 1e-9, -1e-8, 7e-8, -2e-7, 2.9e-7, -5e-7][below(9)]!;
  const angle = random() * Math.PI;
  const [c, s] = [Math.cos(angle), Math.sin(angle)];
  const turned = (x: number, y: number): [number, number] => [c * x - s * y + off(), s * x + c * y + off()];
  const count = 4 + below(24);
  if (seed % 3 === 0)
    return Array.from({ length: count }, (): Ring => {
      const [x, y] = [below(8) / 10, below(3) / 10];
      const [w, h] = [(1 + below(4)) / 10, (1 + below(2)) / 10];
      return [turned(x, y), turned(x + w, y), turned(x + w, y + h), turned(x, y + h)];
    });
  if (seed % 3 === 1)
    return Array.from({ length: count }, (_, i): Ring => [turned(0.3, 0), turned(Math.cos(i / 9) / 7, Math.sin(i / 9) / 7), turned(Math.cos((i + 1 + below(3)) / 9) / 7, Math.sin((i + 1) / 9) / 7)]);
  const lattice: Ring[] = [];
  while (lattice.length < count) {
    const [a, b, d] = [0, 1, 2].map(() => [below(5), below(5)] as const);
    if ((b![0] - a![0]) * (d![1] - a![1]) === (b![1] - a![1]) * (d![0] - a![0])) continue;
    lattice.push([turned(a![0] / 4, a![1] / 4), turned(b![0] / 4, b![1] / 4), turned(d![0] / 4, d![1] / 4)]);
  }
  return lattice;
}

const square = [{ x: 0, y: 0 }, { x: 1, y: 0 }, { x: 1, y: 0 }, { x: 1, y: 1 }, { x: 0, y: 1 }, { x: 0, y: 0 }];

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "agave-profiles": group("agave-profiles"),
    "frost-sag-leaf": group("frost-sag-leaf"),
    "thin-slivers": group("thin-slivers"),
    "nanometre-coincident-edges": group("nanometre-coincident-edges"),
    "non-parallel-overlaps": group("non-parallel-overlaps"),
    "micrometre-resolution": group("micrometre-resolution"),
    "near-vertical-prisms": group("near-vertical-prisms"),
    "fine-detail": group("fine-detail"),
    "unclosed-states": {
      subject: () => ({ projection: vectors.unclosed.map((item) => ({ area: judge({ ...item, clipping: "relative" }).area })) }),
    },
    "seeded-degeneracies": {
      subject: () => ({ projection: Array.from({ length: 600 }, (_, seed) => {
        const polygons = degenerate(seed);
        judge({ name: `seed ${seed}`, polygons, clipping: "relative" });
        return { area: significant(areaOf(unionPolygons(points(polygons))), 3) };
      }) }),
    },
    "dangling-outline": {
      subject: () => ({ projection: vectors.strokes.map((item) => {
        const union = unionPolygons(points(item.polygons));
        const flat = union.flat();
        const bounds = [Math.min(...flat.map((p) => p.x)), Math.min(...flat.map((p) => p.y)), Math.max(...flat.map((p) => p.x)), Math.max(...flat.map((p) => p.y))].map((value) => Number(value.toFixed(8)));
        return { area: significant(areaOf(union), 7), bounds };
      }) }),
    },
    "independent-area": {
      subject: () => ({ projection: [...vectors.cases, ...vectors.unclosed, ...vectors.strokes].map((item) => significant(coveredArea(points(item.polygons)), 5)) }),
    },
    "duplicate-points": {
      subject: () => {
        const union = unionPolygons([square]);
        if (union.length !== 1) throw new Error(`a square with a doubled corner has ${union.length} rings`);
        if (Math.abs(ringArea(union[0]!) - 1) > 5e-13) throw new Error("the square has not the area 1");
        return { projection: { rings: union.length, area: significant(areaOf(union), 8) } };
      },
    },
    "no-area": {
      subject: () => ({ projection: { rings: unionPolygons([[{ x: 0, y: 0 }, { x: 1, y: 0 }, { x: 2, y: 0 }]]).length } }),
    },
    "bead-masses": {
      subject: () => ({
        projection: masses.map((mass) => {
          const union = unionPolygons(points(mass.polygons));
          const area = areaOf(union);
          if (mass.step !== 2) {
            const expected = clippingArea(mass.polygons);
            if (Math.abs(area - expected) > 1e-6 * expected) throw new Error(`${mass.name}: area ${area} differs from polygon-clipping ${expected}`);
          }
          const flat = union.flat();
          const bounds = [Math.min(...flat.map((p) => p.x)), Math.min(...flat.map((p) => p.y)), Math.max(...flat.map((p) => p.x)), Math.max(...flat.map((p) => p.y))].map((value) => Number(value.toFixed(8)));
          return { area: significant(area, 7), bounds };
        }),
      }),
    },
  },
});
