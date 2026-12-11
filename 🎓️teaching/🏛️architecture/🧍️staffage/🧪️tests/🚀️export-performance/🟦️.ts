/** 🚀 Subject of the export performance: the linear exact distance transform, the feature width, the thermal session, the pinned digests of exported frames and the cost guards of the owned export; scipy, shapely and python's hashlib (🐍️.py) judge what the subject hands over.
 *
 * @see ../../🧫️fixtures/🚀️export-performance/🔣️.json — the language-agnostic vectors
 * @see ./🐍️.py — the oracle
 * @see ../../🔨️modules/🖨️representation/📐️measure/🟦️.ts — squaredDistanceTransform, featureWidthMm
 * @see ../../🔨️modules/🌡️thermal/🕰️timeline/🟦️.ts — solveThermalAt with a session
 */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdtempSync, readFileSync, readdirSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Asset, Environment } from "../../🧬️schema/🟦️.ts";
import { exportCast } from "../../🔨️modules/📤️export/🎭️cast/🟦️.ts";
import { defaultDepictionOptions, depict } from "../../🔨️modules/🎨️depiction/🟦️.ts";
import { writeSvg } from "../../🔨️modules/📤️export/🖼️svg/🟦️.ts";
import { figureState } from "../../🧫️fixtures/🧱️synthetic-figure/🟦️.ts";
import type { CastManifest } from "../../🔨️modules/📤️export/🎭️cast/🧬️schema/🟦️.ts";
import { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles, loadEnvironments } from "../../🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { type DistanceWindow, featureWidthMm, makeScratch, squaredDistanceTransform } from "../../🔨️modules/🖨️representation/📐️measure/🟦️.ts";
import { solveThermalAt, thermalSession } from "../../🔨️modules/🌡️thermal/🟦️.ts";
import type { EvaluationQuery } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { fixture } from "../🧰️support/🧰️.ts";

type Distance = { name: string; image: string[]; squared: number[][] | null };
type Shape = { name: string; rings: { x: number; y: number }[][]; minFeatureMm: number; analyticMm: number | null; referenceMm: number };
type Digests = Record<string, { frames: string[]; sha256: Record<string, string> }>;
type Vectors = { distance: Distance[]; featureWidth: Shape[]; castDigests: Digests };

const vectors = fixture<Vectors>("🚀️export-performance");
const castVectors = fixture<{ manifest: CastManifest }>("🎭️cast-export");
const INF = 1e20;
const engineIndependent = (svg: string): string => svg.replace(/"revision": "sha256:[0-9a-f]{64}"/gu, '"revision": "sha256:0"').replace(/data-value="([^"]*)"/gu, (_, v: string) => `data-value="${Number(Number(v).toPrecision(4))}"`);

const sourcesOf = (image: readonly string[]): { source: Uint8Array; nx: number; ny: number } => {
  const nx = image[0]!.length;
  const ny = image.length;
  const source = new Uint8Array(nx * ny);
  image.forEach((row, y) => [...row].forEach((cell, x) => (source[y * nx + x] = cell === "#" ? 1 : 0)));
  return { source, nx, ny };
};

function bruteForce(source: Uint8Array, nx: number, ny: number): number[] {
  const cells: [number, number][] = [];
  for (let i = 0; i < source.length; i++) if (source[i] === 1) cells.push([i % nx, Math.floor(i / nx)]);
  return Array.from({ length: nx * ny }, (_, i) => cells.reduce((best, [x, y]) => Math.min(best, (x - (i % nx)) ** 2 + (y - Math.floor(i / nx)) ** 2), INF));
}

function lcg(seed: number): () => number {
  let state = seed;
  return () => (state = (state * 1103515245 + 12345) % 2147483648) / 2147483648;
}

const cpuSeconds = (body: () => void): number => {
  const before = process.cpuUsage();
  body();
  const used = process.cpuUsage(before);
  return (used.user + used.system) / 1e6;
};
const strip = (field: unknown): unknown => JSON.parse(JSON.stringify(field));

async function catalogSetup(): Promise<{ readonly asset: (id: string) => Asset; readonly preset: (id: string) => Environment }> {
  const catalog = await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT, undefined, new Set(["panel-radiator", "walking-commuter"]));
  const presets = new Map(((await loadEnvironments(DEFAULT_CATALOG_ROOT))?.presets ?? []).map((p) => [p.id, p.environment]));
  return { asset: (id) => catalog.assets.find((a) => a.id === id)!, preset: (id) => presets.get(id)! };
}

async function exported(ids: readonly string[]): Promise<{ out: string; indexes: Awaited<ReturnType<typeof exportCast>> }> {
  const out = mkdtempSync(join(tmpdir(), "staffage-perf-"));
  return { out, indexes: await exportCast(castVectors.manifest, ids, out) };
}

const numbers = (svg: string): number[] => [...svg.matchAll(/ d="([^"]*)"/gu)].flatMap((match) => match[1]!.match(/-?\d*\.?\d+/gu)!.map(Number));

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "distance-vectors": {
      subject: () => ({
        projection: Object.fromEntries(vectors.distance.map(({ name, image, squared }) => {
          const { source, nx, ny } = sourcesOf(image);
          const grid = squaredDistanceTransform(source, nx, ny);
          if (squared === null) assert.ok([...grid].every((value) => value === INF));
          else assert.deepEqual([...grid], squared.flat());
          return [name, squared === null ? null : [...grid]];
        })),
      }),
    },
    "distance-brute-force": {
      subject: () => {
        const next = lcg(42);
        const scratch = makeScratch(40, 40);
        const rounds: unknown[] = [];
        for (let round = 0; round < 60; round++) {
          const nx = 2 + Math.floor(next() * 38);
          const ny = 2 + Math.floor(next() * 38);
          const density = [0.002, 0.02, 0.2, 0.7][round % 4]!;
          const source = new Uint8Array(nx * ny);
          for (let i = 0; i < source.length; i++) source[i] = next() < density ? 1 : 0;
          const truth = bruteForce(source, nx, ny);
          const grid = [...squaredDistanceTransform(source, nx, ny, makeScratch(nx, ny))];
          assert.deepEqual(grid, truth, `round ${round}`);
          const reused = nx * ny <= scratch.grid.length ? [...squaredDistanceTransform(source, nx, ny, scratch).subarray(0, nx * ny)] : null;
          if (reused !== null) assert.deepEqual(reused, truth);
          rounds.push({ nx, ny, source: [...source], grid, reused });
        }
        return { raw: JSON.stringify(rounds), projection: { rounds: rounds.length, equalsReference: true, reusedScratchEqualsReference: true } };
      },
    },
    "distance-window": {
      subject: () => {
        const next = lcg(7);
        const cases: unknown[] = [];
        for (let round = 0; round < 40; round++) {
          const nx = 12 + Math.floor(next() * 30);
          const ny = 12 + Math.floor(next() * 30);
          const mask = new Uint8Array(nx * ny);
          const cx = next() * nx;
          const cy = next() * ny;
          const radius = 3 + next() * 8;
          for (let i = 0; i < mask.length; i++) mask[i] = Math.hypot((i % nx) - cx, Math.floor(i / nx) - cy) < radius ? 1 : 0;
          const from = new Int32Array(ny).fill(nx);
          const to = new Int32Array(ny).fill(-1);
          for (let i = 0; i < mask.length; i++)
            if (mask[i] === 1) {
              const y = Math.floor(i / nx);
              const x = i % nx;
              from[y] = Math.min(from[y]!, x);
              to[y] = Math.max(to[y]!, x);
            }
          const source = new Uint8Array(nx * ny);
          for (let i = 0; i < mask.length; i++) source[i] = mask[i] === 1 && next() < 0.15 ? 1 : 0;
          if (!source.some((cell) => cell === 1)) continue;
          const cap = 2 + Math.floor(next() * 6);
          const truth = bruteForce(source, nx, ny);
          for (const sparse of [true, false]) {
            const window: DistanceWindow = { from, to, margin: cap, cap, sparse };
            const grid = squaredDistanceTransform(source, nx, ny, makeScratch(nx, ny), window);
            for (let i = 0; i < mask.length; i++) {
              if (mask[i] === 1 && truth[i]! <= cap * cap) assert.equal(grid[i], truth[i], `round ${round} sparse ${sparse} cell ${i}`);
              if (mask[i] === 1 && truth[i]! > cap * cap) assert.ok(grid[i]! > cap * cap, `round ${round} sparse ${sparse} cell ${i}`);
            }
            cases.push({ nx, ny, source: [...source], mask: [...mask], cap, sparse, grid: [...grid] });
          }
        }
        return { raw: JSON.stringify(cases), projection: { cases: cases.length, exactWithinCap: true, beyondCapAbove: true } };
      },
    },
    "width-lower-bound": {
      subject: () => {
        const rows: { name: string; factor: number; atLeast: number; bound: number; exact: number }[] = [];
        for (const shape of vectors.featureWidth)
          for (const factor of [0.01, 0.3, 0.7, 1, 1.5]) {
            const atLeast = shape.referenceMm * factor;
            const bound = featureWidthMm(shape.rings, shape.minFeatureMm, atLeast);
            assert.ok(bound <= shape.referenceMm);
            if (shape.referenceMm >= atLeast) assert.ok(bound >= atLeast);
            else assert.equal(bound, shape.referenceMm);
            const exact = featureWidthMm(shape.rings, shape.minFeatureMm);
            assert.equal(exact, shape.referenceMm);
            rows.push({ name: shape.name, factor, atLeast, bound, exact });
          }
        return { raw: JSON.stringify(rows), projection: Object.fromEntries(vectors.featureWidth.map((shape) => [shape.name, rows.filter((row) => row.name === shape.name).length])) };
      },
    },
    "width-pinned": {
      subject: () => {
        const rows = vectors.featureWidth.map((shape) => {
          const width = featureWidthMm(shape.rings, shape.minFeatureMm);
          assert.equal(width, shape.referenceMm);
          assert.equal(featureWidthMm(shape.rings, shape.minFeatureMm), shape.referenceMm);
          if (shape.analyticMm !== null) assert.ok(Math.abs(width - shape.analyticMm) < 0.1);
          return { name: shape.name, width };
        });
        return { raw: JSON.stringify(rows), projection: Object.fromEntries(vectors.featureWidth.map((shape) => [shape.name, { pinned: true, nearShapely: true, nearAnalytic: true }])) };
      },
    },
    "width-memo": {
      subject: () => {
        const base = vectors.featureWidth[0]!;
        const moved = base.rings.map((ring) => ring.map((p) => ({ x: p.x, y: p.y * 1.5 })));
        const differs = featureWidthMm(moved, base.minFeatureMm) !== featureWidthMm(base.rings, base.minFeatureMm);
        assert.ok(differs);
        assert.equal(featureWidthMm(base.rings, base.minFeatureMm), base.referenceMm);
        return { projection: { movedDiffers: differs, baseStillPinned: true } };
      },
    },
    "session-shared-fields": {
      subject: async () => {
        const { asset, preset } = await catalogSetup();
        const walker = asset("walking-commuter");
        const environment = preset("winter-overcast");
        const times = [0, 0.4, 1.1, 2.9, 7.3, 0.4, 400, 401.5, 399, 1200, 5.5];
        const shared = thermalSession();
        const pairs: { timeS: number; shared: unknown; alone: unknown }[] = [];
        for (const timeS of times) {
          const query: EvaluationQuery = { kind: "clip", clip: "walk-cycle", timeS };
          const withSession = strip(solveThermalAt(walker, query, environment, { session: shared }));
          const alone = strip(solveThermalAt(walker, query, environment));
          assert.deepEqual(withSession, alone, `walker t=${timeS}`);
          pairs.push({ timeS, shared: withSession, alone });
        }
        return { raw: JSON.stringify(pairs), projection: { identical: true, frames: times.length } };
      },
    },
    "session-timeline-fields": {
      subject: async () => {
        const { asset, preset } = await catalogSetup();
        const radiator = asset("panel-radiator");
        const timeline = { keys: [{ t: 0, environment: preset("office-neutral"), ease: "linear" as const }, { t: 100, environment: preset("summer-hot-sun"), ease: "linear" as const }] };
        const shared = thermalSession();
        const times = [0, 3, 3.5, 20, 60, 100, 41];
        const pairs: { timeS: number; shared: unknown; alone: unknown }[] = [];
        for (const timeS of times) {
          const query = { kind: "pose", pose: "comfort", timeS } as unknown as EvaluationQuery;
          const withSession = strip(solveThermalAt(radiator, query, timeline, { session: shared }));
          const alone = strip(solveThermalAt(radiator, query, timeline));
          assert.deepEqual(withSession, alone, `radiator t=${timeS}`);
          pairs.push({ timeS, shared: withSession, alone });
        }
        return { raw: JSON.stringify(pairs), projection: { identical: true, frames: times.length } };
      },
    },
    "session-fewer-evaluations": {
      subject: async () => {
        const { asset, preset } = await catalogSetup();
        const walker = asset("walking-commuter");
        const environment = preset("winter-overcast");
        const frames = Array.from({ length: 12 }, (_, i) => i * 0.5);
        const counted = (session: ReturnType<typeof thermalSession> | undefined): number => {
          let calls = 0;
          const options = { evaluate: (a: Asset, q: EvaluationQuery) => (calls++, evaluate(a, q)), ...(session ? { session } : {}) };
          for (const timeS of frames) solveThermalAt(walker, { kind: "clip", clip: "walk-cycle", timeS }, environment, options);
          return calls;
        };
        const alone = counted(undefined);
        const shared = counted(thermalSession());
        assert.ok(shared < alone * 0.8);
        return { raw: JSON.stringify({ alone, shared, frames: frames.length }), projection: { fewerThanFourFifths: true, frames: frames.length } };
      },
    },
    "frames-pinned": {
      subject: async () => {
        const ids = Object.keys(vectors.castDigests);
        const { out, indexes } = await exported(ids);
        try {
          assert.deepEqual(indexes.map((index) => index.cast), ids);
          const casts: Record<string, unknown> = {};
          const projection: Record<string, unknown> = {};
          for (const index of indexes) {
            const pinned = vectors.castDigests[index.cast]!;
            assert.deepEqual(index.frames, pinned.frames);
            const files = readdirSync(join(out, index.cast)).sort();
            assert.deepEqual(files, Object.keys(pinned.sha256).sort());
            const texts = Object.fromEntries(files.map((name) => [name, readFileSync(join(out, index.cast, name), "utf8")]));
            const boxes = new Set(files.filter((name) => name.endsWith(".svg")).map((name) => /<svg [^>]*width="([0-9.]+)mm" height="([0-9.]+)mm" viewBox="0 0 ([0-9.]+) ([0-9.]+)"/u.exec(texts[name]!)!.slice(1).join(" ")));
            assert.equal(boxes.size, 1);
            const [width, height, viewWidth, viewHeight] = [...boxes][0]!.split(" ");
            assert.deepEqual([viewWidth, viewHeight], [width, height]);
            for (const name of files) assert.equal(createHash("sha256").update(engineIndependent(texts[name]!)).digest("hex"), pinned.sha256[name], `${index.cast}/${name}`);
            casts[index.cast] = { frames: index.frames, files: texts };
            projection[index.cast] = { frames: pinned.frames, files: Object.keys(pinned.sha256).sort(), oneSizeEqualToViewBox: true, digestsMatch: true };
          }
          assert.deepEqual(readdirSync(out).sort(), [...ids].sort());
          return { raw: JSON.stringify(casts), projection };
        } finally {
          rmSync(out, { recursive: true, force: true });
        }
      },
    },
    "frames-digits": {
      subject: async () => {
        const { out } = await exported(["walker-thermal"]);
        try {
          const svg = readFileSync(join(out, "walker-thermal", "0000.svg"), "utf8");
          const values = [...svg.matchAll(/data-value="([^"]*)"/gu)].map((match) => match[1]!);
          const digits = (value: string): number => value.replace(/^-?0?\.?0*/u, "").replace(/e.*$/u, "").replace(".", "").length;
          assert.ok(values.length > 5);
          for (const value of values) assert.ok(digits(value) <= 6, value);
          return { raw: JSON.stringify(values), projection: { moreThanFive: true, atMostSixDigits: true } };
        } finally {
          rmSync(out, { recursive: true, force: true });
        }
      },
    },
    "cost-transform": {
      subject: () => {
        const nx = 1600;
        const ny = 1560;
        const source = new Uint8Array(nx * ny);
        for (let y = 600; y < 900; y++) for (let x = 500; x < 1100; x++) source[y * nx + x] = 1;
        const scratch = makeScratch(nx, ny);
        squaredDistanceTransform(source, nx, ny, scratch);
        const seconds = cpuSeconds(() => void squaredDistanceTransform(source, nx, ny, scratch));
        return { raw: JSON.stringify({ seconds, budget: 5, nx, ny }), projection: { underBudget: seconds < 5 } };
      },
    },
    "cost-capped-width": {
      subject: () => {
        const shape = vectors.featureWidth.find((candidate) => candidate.name === "large-capped-raster")!;
        const seconds = cpuSeconds(() => void featureWidthMm(shape.rings.map((ring) => ring.map((p) => ({ x: p.x + 0.0001, y: p.y }))), shape.minFeatureMm));
        return { raw: JSON.stringify({ seconds, budget: 30 }), projection: { underBudget: seconds < 30 } };
      },
    },
    "compact-frame-form": {
      subject: () => {
        const scene = depict(figureState(50), { ...defaultDepictionOptions("realistic", "light-line", "en", 50), annotations: { dimensions: false, scaleBar: false, legend: false, labels: false, ground: false } });
        const plain = writeSvg(scene);
        const compact = writeSvg(scene, { compact: true });
        assert.deepEqual(numbers(compact), numbers(plain));
        assert.match(compact, /<g id="staffage-[^"]*" inkscape:groupmode="layer"[^>]* fill-rule="evenodd" stroke-linecap="round" stroke-linejoin="round">/u);
        assert.equal(/<path[^>]* stroke-line(cap|join)=/u.test(compact), false);
        assert.equal(/<path id=/u.test(compact), false);
        return { raw: JSON.stringify({ plain, compact }), projection: { sameNumbers: true, presentationOnGroups: true, noPathPresentation: true, noBarePathIds: true } };
      },
    },
  },
});
