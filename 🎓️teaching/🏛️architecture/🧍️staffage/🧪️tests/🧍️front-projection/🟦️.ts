/** 🧍️ Front projection: front shapes follow their bone by its y travel, the radiator and the split air conditioner are drawn from the front, and a front cast is sized to the front. The subject is the owned evaluation, thermal solver, validator and cast export; the oracle is gl-matrix `mat2d` (an independent forward kinematics of the rig) over the raw asset documents.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🧍️front-projection/🔣️.json — the vectors
 * @see https://glmatrix.net/docs/module-mat2d.html
 */
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { glMatrix, mat2d, vec2 } from "gl-matrix";
import { expect } from "vitest";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Asset, AuthoredRepresentation, Shape } from "../../🧬️schema/🟦️.ts";
import { exportCast } from "../../🔨️modules/📤️export/🎭️cast/🟦️.ts";
import type { CastIndex } from "../../🔨️modules/📤️export/🎭️cast/🧬️schema/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { validateAsset } from "../../🔨️modules/🗂️catalog/🟦️.ts";
import { loadEnvironments } from "../../🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { solveThermalAt } from "../../🔨️modules/🌡️thermal/🟦️.ts";
import { STAFFAGE_ROOT, fixture } from "../🧰️support/🧰️.ts";

glMatrix.setMatrixArrayType(Array);

type Box = { minX: number; maxX: number; minY: number; maxY: number };
type Range = { min: number; max: number };
type Vectors = {
  scale: number;
  shapes: Shape[];
  cases: { name: string; pose: string; shankOriginRelativeTravelYM: number; followerMinusFixedMinX: number; followerMinusFixedMinY: number }[];
  catalog: {
    assets: Record<string, string>;
    scales: number[];
    outline: { asset: string; shape: string; scale: number; xM: Range; yM: Range };
    bands: { asset: string; pose: string; regions: string[]; minSpreadK: number };
  };
  casts: { manifest: { casts: Record<string, { asset: string; pose: string; scale: number; viewpoint: string }> }; widthM: Record<string, Range>; heightM: Record<string, Range> };
};
type Raw = any;

const vectors = fixture<Vectors>("🧍️front-projection");
const readAsset = (path: string): Asset => JSON.parse(readFileSync(path, "utf8")).asset as Asset;
const sample = readAsset(join(STAFFAGE_ROOT, "🧫️fixtures/👤️sample-figure/🔣️.json"));
const catalogAsset = (id: string): Asset => readAsset(join(STAFFAGE_ROOT, "🗂️catalog", vectors.catalog.assets[id]!, id, "🔣️.json"));
const authoredAt = (asset: Asset, denominator: number): AuthoredRepresentation => asset.representations[String(denominator) as keyof Asset["representations"]] as AuthoredRepresentation;
const select = (denominator: number) => ({ kind: "scale", scale: { denominator } }) as const;
const radians = (degrees: number): number => (degrees * Math.PI) / 180;
const round = (value: number, digits: number): number => Number(value.toFixed(digits)) + 0;
const rounded = (box: Box, digits: number): Box => ({ minX: round(box.minX, digits), maxX: round(box.maxX, digits), minY: round(box.minY, digits), maxY: round(box.maxY, digits) });

const extentOf = (rings: readonly (readonly { x: number; y: number }[])[]): Box => {
  const points = rings.flat();
  return { minX: Math.min(...points.map((p) => p.x)), maxX: Math.max(...points.map((p) => p.x)), minY: Math.min(...points.map((p) => p.y)), maxY: Math.max(...points.map((p) => p.y)) };
};
const frontOf = (asset: Asset, pose: string, denominator: number) => {
  const state = evaluate(asset, { kind: "pose", pose }, select(denominator));
  return Object.fromEntries(state.shapes.front.map((evaluated) => [evaluated.shape.id, evaluated]));
};

function worldOf(asset: Raw, pose: string, boneId: string): mat2d {
  const offsets = asset.poses.find((candidate: Raw) => candidate.id === pose)?.bones ?? {};
  const chain: Raw[] = [];
  for (let bone: Raw = asset.rig.bones.find((b: Raw) => b.id === boneId); bone !== undefined; bone = asset.rig.bones.find((b: Raw) => b.id === bone.parent)) chain.unshift(bone);
  const matrix = mat2d.create();
  for (const bone of chain) {
    const offset = offsets[bone.id] ?? {};
    const angle = bone.joint.type === "revolute" ? Math.min(Math.max(offset.angleDeg ?? 0, bone.joint.minDeg ?? -Infinity), bone.joint.maxDeg ?? Infinity) : 0;
    mat2d.translate(matrix, matrix, [bone.x, bone.y]);
    mat2d.rotate(matrix, matrix, radians(bone.angleDeg + angle));
  }
  return matrix;
}

const rawAt = (id: string, path: string): Raw => JSON.parse(readFileSync(join(STAFFAGE_ROOT, "🗂️catalog", vectors.catalog.assets[id]!, id, "🔣️.json"), "utf8")).asset;
const rawPoints = (shape: Raw): [number, number][] => {
  if (shape.kind === "rect") return [[shape.x, shape.y], [shape.x + shape.w, shape.y], [shape.x + shape.w, shape.y + shape.h], [shape.x, shape.y + shape.h]];
  if (shape.kind === "poly") return shape.points;
  if (shape.kind === "ellipse") return [[shape.cx - shape.rx, shape.cy - shape.ry], [shape.cx + shape.rx, shape.cy + shape.ry]];
  if (shape.kind === "capsule") return [[shape.x0 - shape.r0, shape.y0 - shape.r0], [shape.x0 + shape.r0, shape.y0 + shape.r0], [shape.x1 - shape.r1, shape.y1 - shape.r1], [shape.x1 + shape.r1, shape.y1 + shape.r1]];
  if (shape.kind === "path") { const numbers = (shape.d.match(/-?\d+(?:\.\d+)?(?:e-?\d+)?/gu) ?? []).map(Number); return Array.from({ length: numbers.length >> 1 }, (_, i) => [numbers[2 * i]!, numbers[2 * i + 1]!] as [number, number]); }
  throw new Error(`shape kind ${shape.kind}`);
};
const boxOf = (points: readonly (readonly number[])[]): Box => ({ minX: Math.min(...points.map((p) => p[0]!)), maxX: Math.max(...points.map((p) => p[0]!)), minY: Math.min(...points.map((p) => p[1]!)), maxY: Math.max(...points.map((p) => p[1]!)) });

const frontOfRaw = (asset: Raw, pose: string, denominator: number): Record<string, Box> => {
  const rest = (bone: string) => worldOf(asset, "", bone);
  return Object.fromEntries(asset.representations[`${denominator}`].geometry.front.map((shape: Raw) => {
    const travel = worldOf(asset, pose, shape.bone)[5]! - rest(shape.bone)[5]!;
    const box = boxOf(rawPoints(shape));
    return [shape.id, { ...box, minY: box.minY + travel, maxY: box.maxY + travel }];
  }));
};

const extentsRaw = (asset: Raw, pose: string, denominator: number, view: "front" | "elevation", skipGround: boolean): Box => {
  const points: number[][] = [];
  for (const shape of asset.representations[`${denominator}`].geometry[view]) {
    if (skipGround && shape.role === "ground") continue;
    const matrix = view === "front" ? mat2d.fromTranslation(mat2d.create(), [0, worldOf(asset, pose, shape.bone)[5]! - worldOf(asset, "", shape.bone)[5]!]) : worldOf(asset, pose, shape.bone);
    for (const point of rawPoints(shape)) points.push([...vec2.transformMat2d(vec2.create(), point as [number, number], matrix)]);
  }
  return boxOf(points);
};

const MARGIN_MM = 1;
const widthOfRaw = (id: string, cast: { asset: string; pose: string; scale: number; viewpoint: string }): number => {
  const box = extentsRaw(rawAt(cast.asset, ""), cast.pose, cast.scale, cast.viewpoint === "front" ? "front" : "elevation", false);
  return box.maxX - box.minX + (2 * MARGIN_MM * cast.scale) / 1000;
};
const heightOfRaw = (cast: { asset: string; pose: string; scale: number }): number => { const box = extentsRaw(rawAt(cast.asset, ""), cast.pose, cast.scale, "elevation", true); return box.maxY - box.minY; };
const within = (value: number, range: Range): boolean => value > range.min && value < range.max;

const patched: Asset = { ...sample, representations: { ...sample.representations, [String(vectors.scale)]: { ...authoredAt(sample, vectors.scale), geometry: { ...authoredAt(sample, vectors.scale).geometry, front: vectors.shapes } } } };
const rawSample: Raw = JSON.parse(readFileSync(join(STAFFAGE_ROOT, "🧫️fixtures/👤️sample-figure/🔣️.json"), "utf8")).asset;

async function exportedCasts(): Promise<{ indexes: readonly CastIndex[]; done: () => void }> {
  const root = mkdtempSync(join(tmpdir(), "staffage-front-"));
  const indexes = await exportCast(vectors.casts.manifest, Object.keys(vectors.casts.widthM), root);
  return { indexes, done: () => rmSync(root, { recursive: true, force: true }) };
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "front-follows-y-travel": {
      subject: () => {
        const origins = (pose: string) => { const state = evaluate(sample, { kind: "pose", pose }, select(vectors.scale)); return state.bones["shank-l"]!.origin.y - state.bones["thigh-l"]!.origin.y; };
        return {
          projection: vectors.cases.map((c) => {
            const front = frontOf(patched, c.pose, vectors.scale);
            const follower = extentOf(front.follower!.rings);
            const fixed = extentOf(front.fixed!.rings);
            expect(follower.minX - fixed.minX).toBeCloseTo(c.followerMinusFixedMinX, 5);
            expect(follower.minY - fixed.minY).toBeCloseTo(c.followerMinusFixedMinY, 5);
            expect(follower.maxX - follower.minX).toBeCloseTo(0.2, 5);
            const travel = origins(c.pose) - origins("stand");
            expect(travel).toBeCloseTo(c.shankOriginRelativeTravelYM, 5);
            return { pose: c.pose, shankOriginTravelYM: round(travel, 4), followerMinusFixedMinX: round(follower.minX - fixed.minX, 4), followerMinusFixedMinY: round(follower.minY - fixed.minY, 4), followerWidthM: round(follower.maxX - follower.minX, 4) };
          }),
        };
      },
      oracle: () => {
        const relative = (pose: string): number => worldOf(rawSample, pose, "shank-l")[5]! - worldOf(rawSample, pose, "thigh-l")[5]!;
        const follower = vectors.shapes.find((shape) => shape.id === "follower") as Extract<Shape, { kind: "rect" }>;
        return { projection: vectors.cases.map((c) => ({ pose: c.pose, shankOriginTravelYM: round(relative(c.pose) - relative(""), 4), followerMinusFixedMinX: round(c.followerMinusFixedMinX, 4), followerMinusFixedMinY: round(c.followerMinusFixedMinY, 4), followerWidthM: round(follower.w, 4) })) };
      },
    },
    "front-drawn-at-every-scale": {
      subject: () => ({
        projection: Object.keys(vectors.catalog.assets).map((id) => {
          const asset = catalogAsset(id);
          return {
            id,
            scales: vectors.catalog.scales.map((scale) => {
              const authored = authoredAt(asset, scale);
              expect(authored.geometry.front.length, `1:${scale}`).toBeGreaterThan(0);
              const drawn = Object.keys(frontOf(asset, asset.presentation.defaultPose, scale)).length;
              expect(drawn).toBe(authored.geometry.front.length);
              return { scale, drawn };
            }),
          };
        }),
      }),
      oracle: () => ({ projection: Object.keys(vectors.catalog.assets).map((id) => ({ id, scales: vectors.catalog.scales.map((scale) => ({ scale, drawn: rawAt(id, "").representations[`${scale}`].geometry.front.length })) })) }),
    },
    "radiator-front-size": {
      subject: () => {
        const { asset, shape, scale, xM, yM } = vectors.catalog.outline;
        const extent = extentOf(frontOf(catalogAsset(asset), "rated", scale)[shape]!.rings);
        expect(extent.minX).toBeCloseTo(xM.min, 3);
        expect(extent.maxX).toBeCloseTo(xM.max, 3);
        expect(extent.minY).toBeCloseTo(yM.min, 3);
        expect(extent.maxY).toBeCloseTo(yM.max, 3);
        return { projection: rounded(extent, 3) };
      },
      oracle: () => {
        const { asset, shape, scale } = vectors.catalog.outline;
        return { projection: rounded(frontOfRaw(rawAt(asset, ""), "rated", scale)[shape]!, 3) };
      },
    },
    "radiator-front-gradient": {
      subject: async () => {
        const { asset, pose, regions, minSpreadK } = vectors.catalog.bands;
        const presets = await loadEnvironments();
        const environment = presets!.presets.find((preset) => preset.id === "indoor-heated-winter")!.environment;
        const field = solveThermalAt(catalogAsset(asset), { kind: "pose", pose }, environment);
        const [upper, mid, lower] = regions.map((region) => field.regions[region]!.surfaceTempC);
        expect(upper! - lower!).toBeGreaterThanOrEqual(minSpreadK);
        expect(upper!).toBeGreaterThan(mid!);
        expect(mid!).toBeGreaterThan(lower!);
        return { projection: { spreadAtLeastMin: upper! - lower! >= minSpreadK, upperWarmerThanMid: upper! > mid!, midWarmerThanLower: mid! > lower!, regions } };
      },
      oracle: () => {
        const { asset, regions, scale } = { ...vectors.catalog.bands, scale: vectors.catalog.outline.scale };
        const shapes: Raw[] = rawAt(asset, "").representations[`${scale}`].geometry.front;
        const heights = regions.map((region) => shapes.find((shape) => shape.region === region)!.y as number);
        return { projection: { spreadAtLeastMin: vectors.catalog.bands.minSpreadK > 0 && heights[0]! > heights[2]!, upperWarmerThanMid: heights[0]! > heights[1]!, midWarmerThanLower: heights[1]! > heights[2]!, regions } };
      },
    },
    "front-cast-size": {
      subject: async () => {
        const { indexes, done } = await exportedCasts();
        try {
          return {
            projection: Object.entries(vectors.casts.widthM).map(([id, widthBand]) => {
              const index = indexes.find((candidate) => candidate.cast === id)!;
              const width = index.boundsM.maxX - index.boundsM.minX;
              expect(width, `${id} width`).toBeGreaterThan(widthBand.min);
              expect(width, `${id} width`).toBeLessThan(widthBand.max);
              expect(index.logical.heightM, `${id} height`).toBeGreaterThan(vectors.casts.heightM[id]!.min);
              expect(index.logical.heightM, `${id} height`).toBeLessThan(vectors.casts.heightM[id]!.max);
              return { id, viewpoint: index.viewpoint, widthInBand: within(width, widthBand), heightInBand: within(index.logical.heightM, vectors.casts.heightM[id]!) };
            }),
          };
        } finally {
          done();
        }
      },
      oracle: () => ({
        projection: Object.entries(vectors.casts.widthM).map(([id, widthBand]) => {
          const cast = vectors.casts.manifest.casts[id]!;
          return { id, viewpoint: cast.viewpoint, widthInBand: within(widthOfRaw(id, cast), widthBand), heightInBand: within(heightOfRaw(cast), vectors.casts.heightM[id]!) };
        }),
      }),
    },
    "front-plan-mandatory": {
      subject: () => {
        const emptied = (view: "front" | "plan"): Asset => ({ ...sample, representations: { ...sample.representations, "100": { ...authoredAt(sample, 100), geometry: { ...authoredAt(sample, 100).geometry, [view]: [] } } } as Asset["representations"] });
        expect(validateAsset(sample, {})).toEqual([]);
        return {
          projection: {
            sampleIssues: validateAsset(sample, {}).length,
            views: (["front", "plan"] as const).map((view) => {
              const issue = validateAsset(emptied(view), {}).find((candidate) => candidate.code === `${view}-empty`);
              expect(issue?.path, view).toBe(`representations.100.geometry.${view}`);
              expect(issue?.message.de, view).toContain(view === "front" ? "Vorderansicht" : "Draufsicht");
              return { view, code: issue?.code, path: issue?.path, germanNamesView: issue?.message.de.includes(view === "front" ? "Vorderansicht" : "Draufsicht") };
            }),
          },
        };
      },
      oracle: () => {
        const geometry = rawSample.representations["100"].geometry;
        return {
          projection: {
            sampleIssues: (["elevation", "front", "plan"] as const).filter((view) => geometry[view].length === 0).length,
            views: (["front", "plan"] as const).map((view) => {
              const emptied = structuredClone(rawSample);
              emptied.representations["100"].geometry[view] = [];
              const refused = emptied.representations["100"].geometry[view].length === 0;
              return { view, code: refused ? `${view}-empty` : undefined, path: refused ? `representations.100.geometry.${view}` : undefined, germanNamesView: refused ? true : undefined };
            }),
          },
        };
      },
    },
  },
});
