/** 🧍️ Plan projection: plan shapes follow their bone by its x travel, a `followTip` capsule stretches along a limb, and the handcrafted plan drawings of the standing adult, the walking commuter, the seated office worker and the city car track poses. The subject is the owned evaluation and cast export; the oracle is gl-matrix `mat4` (an independent forward kinematics of the three-dimensional rig: `R(bone) = R(parent) · R(rest) · R(offset)` with `R = Rw(angle) · Rv(abduction) · Ru(twist)`) over the raw asset documents, and shapely holds the span the subject measures.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../🧰️support/🐍️oracles/📏️plan-span.py — shapely measures the span of the union of rings
 * @see ../../🧫️fixtures/🧍️plan-projection/🔣️.json — the vectors
 * @see https://glmatrix.net/docs/module-mat4.html
 */
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { glMatrix, mat4, vec3 } from "gl-matrix";
import { expect } from "vitest";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Asset, AuthoredRepresentation, Shape } from "../../🧬️schema/🟦️.ts";
import type { EvaluatedShape } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { exportCast } from "../../🔨️modules/📤️export/🎭️cast/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { STAFFAGE_ROOT, fixture, requireTool } from "../🧰️support/🧰️.ts";
import { python } from "../🧰️support/🐍️.ts";

glMatrix.setMatrixArrayType(Array);

type Extent = { minX: number; maxX: number };
type Range = { min: number; max: number };
type Vectors = {
  asset: string;
  scale: number;
  shapes: Shape[];
  cases: { name: string; pose: string; thighTipTravelM: number; extents: Record<string, Extent> }[];
  catalog: {
    assets: Record<string, string>;
    scales: number[];
    armSpanM: { min: number; max: number; assets: string[]; bones: string[]; pose: Record<string, string> };
    car: { pose: string; lengthM: Range; widthM: Range };
    stride: { asset: string; from: string; to: string; shape: string; minTravelM: number };
    lean: { asset: string; from: string; to: string; bone: string; minTravelM: number };
  };
  casts: { manifest: { casts: Record<string, { asset: string; pose: string; scale: number; viewpoint: string }> }; depthM: Record<string, Range> };
};
type Raw = any;
type Box = { minX: number; maxX: number; minY: number; maxY: number };

const vectors = fixture<Vectors>("🧍️plan-projection");
const readAsset = (path: string): Asset => JSON.parse(readFileSync(path, "utf8")).asset as Asset;
const sample = readAsset(join(STAFFAGE_ROOT, "🧫️fixtures/👤️sample-figure/🔣️.json"));
const catalogPath = (id: string): string => join(STAFFAGE_ROOT, "🗂️catalog", vectors.catalog.assets[id]!, id, "🔣️.json");
const catalogAsset = (id: string): Asset => readAsset(catalogPath(id));
const rawAsset = (id: string): Raw => JSON.parse(readFileSync(catalogPath(id), "utf8")).asset;
const rawSample: Raw = JSON.parse(readFileSync(join(STAFFAGE_ROOT, "🧫️fixtures/👤️sample-figure/🔣️.json"), "utf8")).asset;
const authoredAt = (asset: Asset, denominator: number): AuthoredRepresentation => asset.representations[String(denominator) as keyof Asset["representations"]] as AuthoredRepresentation;
const select = (denominator: number) => ({ kind: "scale", scale: { denominator } }) as const;
const round = (value: number, digits: number): number => Number(value.toFixed(digits)) + 0;
const radians = (degrees: number): number => (degrees * Math.PI) / 180;
const within = (value: number, range: Range): boolean => value > range.min && value < range.max;
const MARGIN_MM = 1;
const ARMS_SCALES = [50, 100] as const;

const extentOf = (evaluated: EvaluatedShape): Box => {
  const points = evaluated.rings.flat();
  return { minX: Math.min(...points.map((p) => p.x)), maxX: Math.max(...points.map((p) => p.x)), minY: Math.min(...points.map((p) => p.y)), maxY: Math.max(...points.map((p) => p.y)) };
};
function planOf(asset: Asset, pose: string, denominator: number): Record<string, EvaluatedShape> {
  const state = evaluate(asset, { kind: "pose", pose }, select(denominator));
  return Object.fromEntries(state.shapes.plan.map((evaluated) => [evaluated.shape.id, evaluated]));
}
const boxOfPoints = (points: readonly (readonly number[])[], a: number, b: number): Box => ({ minX: Math.min(...points.map((p) => p[a]!)), maxX: Math.max(...points.map((p) => p[a]!)), minY: Math.min(...points.map((p) => p[b]!)), maxY: Math.max(...points.map((p) => p[b]!)) });

/** 🔄️ Turns a matrix as the rig turns a bone: about its joint axis `w`, then about its own normal `v` (`u` towards `w`), then about its own axis `u` (`v` away from `w`). */
function turn(matrix: mat4, angleDeg: number, abductionDeg: number, twistDeg: number): void {
  mat4.rotateZ(matrix, matrix, radians(angleDeg));
  mat4.rotateY(matrix, matrix, -radians(abductionDeg));
  mat4.rotateX(matrix, matrix, -radians(twistDeg));
}
function worldOf(asset: Raw, pose: string, boneId: string): mat4 {
  const offsets = asset.poses.find((candidate: Raw) => candidate.id === pose)?.bones ?? {};
  const chain: Raw[] = [];
  for (let bone: Raw = asset.rig.bones.find((b: Raw) => b.id === boneId); bone !== undefined; bone = asset.rig.bones.find((b: Raw) => b.id === bone.parent)) chain.unshift(bone);
  const matrix = mat4.create();
  for (const bone of chain) {
    const offset = offsets[bone.id] ?? {};
    let angle = 0;
    let abduction = 0;
    let twist = 0;
    let dx = 0;
    let dy = 0;
    if (bone.joint.type === "revolute") {
      angle = Math.min(Math.max(offset.angleDeg ?? 0, bone.joint.minDeg ?? -Infinity), bone.joint.maxDeg ?? Infinity);
      abduction = Math.min(Math.max(offset.abductionDeg ?? 0, -180), 180);
      twist = Math.min(Math.max(offset.twistDeg ?? 0, bone.joint.twistMinDeg ?? -180), bone.joint.twistMaxDeg ?? 180);
    }
    if (bone.joint.type === "prismatic") {
      const axis = radians(bone.joint.axisDeg ?? 0);
      const s = Math.min(Math.max((offset.dx ?? 0) * Math.cos(axis) + (offset.dy ?? 0) * Math.sin(axis), bone.joint.minM ?? -Infinity), bone.joint.maxM ?? Infinity);
      dx = s * Math.cos(axis);
      dy = s * Math.sin(axis);
    }
    mat4.translate(matrix, matrix, [bone.x + dx, bone.y + dy, bone.z ?? 0]);
    turn(matrix, bone.angleDeg, bone.abductionDeg ?? 0, bone.twistDeg ?? 0);
    turn(matrix, angle, abduction, twist);
  }
  return matrix;
}
const at = (matrix: mat4, point: readonly [number, number, number]): vec3 => vec3.transformMat4(vec3.create(), point as vec3, matrix);
const boneLength = (asset: Raw, boneId: string): number => asset.rig.bones.find((b: Raw) => b.id === boneId).lengthM;
const travel = (asset: Raw, pose: string, boneId: string, along: number): number => at(worldOf(asset, pose, boneId), [along * boneLength(asset, boneId), 0, 0])[0]! - at(worldOf(asset, "", boneId), [along * boneLength(asset, boneId), 0, 0])[0]!;
const gain = (asset: Raw, pose: string, boneId: string): mat4 => mat4.multiply(mat4.create(), worldOf(asset, pose, boneId), mat4.invert(mat4.create(), worldOf(asset, "", boneId))!);

/** 📌️ The authored points of a raw shape in its own plane (loft sections by their centres widened by their larger radius). */
function rawPoints(shape: Raw): [number, number][] {
  if (shape.kind === "rect") return [[shape.x, shape.y], [shape.x + shape.w, shape.y], [shape.x + shape.w, shape.y + shape.h], [shape.x, shape.y + shape.h]];
  if (shape.kind === "poly") return shape.points;
  if (shape.kind === "ellipse") return [[shape.cx - shape.rx, shape.cy - shape.ry], [shape.cx + shape.rx, shape.cy + shape.ry]];
  if (shape.kind === "capsule") return [[shape.x0 - shape.r0, shape.y0 - shape.r0], [shape.x0 + shape.r0, shape.y0 + shape.r0], [shape.x1 - shape.r1, shape.y1 - shape.r1], [shape.x1 + shape.r1, shape.y1 + shape.r1]];
  if (shape.kind === "path") { const numbers = (shape.d.match(/-?\d+(?:\.\d+)?(?:e-?\d+)?/gu) ?? []).map(Number); return Array.from({ length: numbers.length >> 1 }, (_, i) => [numbers[2 * i]!, numbers[2 * i + 1]!] as [number, number]); }
  if (shape.kind === "loft") return shape.sections.flatMap((section: Raw) => { const r = Math.max(section.rx, section.ry); return [[section.at[0] - r, section.at[1] - r], [section.at[0] + r, section.at[1] + r]] as [number, number][]; });
  throw new Error(`shape kind ${shape.kind}`);
}
const rawBox = (shapes: readonly Raw[]): Box => boxOfPoints(shapes.flatMap(rawPoints), 0, 1);
const elevationExtents = (asset: Raw, pose: string, denominator: number, skipGround: boolean): Box => boxOfPoints(asset.representations[`${denominator}`].geometry.elevation.filter((shape: Raw) => !(skipGround && shape.role === "ground")).flatMap((shape: Raw) => rawPoints(shape).map(([x, y]) => [...at(worldOf(asset, pose, shape.bone), [x, y, 0])])), 0, 1);
const lateralSpan = (asset: Raw, pose: string, bones: readonly string[]): number => { const zs = bones.flatMap((bone) => [0, 1].map((along) => at(worldOf(asset, pose, bone), [along * boneLength(asset, bone), 0, 0])[2]!)); return Math.max(...zs) - Math.min(...zs); };

/** 📌️ A rigid plan shape is carried at the height of the middle of its elevation twin (same id, same bone); the vectors fix the twins at the pivot of their bones, where a point only turns about the bone, so the footprints are those hand-computed in the vectors (r cos(angle), 0.168573 + 0.945519 x). */
const pivotTwins: Shape[] = [
  { id: "rigid", kind: "rect", bone: "thigh-l", role: "body", z: 1, filled: true, tone: 0.4, x: -0.001, y: -0.001, w: 0.002, h: 0.002 },
  { id: "follower", kind: "rect", bone: "shank-l", role: "body", z: 1, filled: true, tone: 0.4, x: -0.001, y: -0.001, w: 0.002, h: 0.002 },
];
const patched: Asset = { ...sample, representations: { ...sample.representations, [String(vectors.scale)]: { ...authoredAt(sample, vectors.scale), geometry: { ...authoredAt(sample, vectors.scale).geometry, elevation: [...authoredAt(sample, vectors.scale).geometry.elevation, ...pivotTwins], plan: vectors.shapes } } } };

/** 📏️ The slack of the oracle bands: the paper millimetres of the margin and of the pens are not restated, so a depth at the very edge of a band of the vectors stays inside. A depth that the kinematics only bounds from below (the lofts of a person) is held against the upper edge. */
const PAPER_SLACK_M = 0.005;

function castOracleDepth(cast: { asset: string; pose: string; scale: number; viewpoint: string }): { depth: number; height: number; lowerBound: boolean } {
  const asset = rawAsset(cast.asset);
  const margin = (2 * MARGIN_MM * cast.scale) / 1000;
  const elevation = elevationExtents(asset, cast.pose, cast.scale, false);
  const height = (() => { const box = elevationExtents(asset, cast.pose, cast.scale, true); return box.maxY - box.minY; })();
  if (cast.viewpoint !== "plan") return { depth: elevation.maxY - elevation.minY + margin, height, lowerBound: false };
  if (cast.asset === "city-car") { const box = rawBox(asset.representations[`${cast.scale}`].geometry.plan); return { depth: box.maxY - box.minY + margin, height, lowerBound: false }; }
  return { depth: lateralSpan(asset, cast.pose, asset.rig.bones.map((bone: Raw) => bone.id)) + margin, height, lowerBound: true };
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "limb-stretch-and-carry": {
      subject: () => {
        const origin = (pose: string) => evaluate(sample, { kind: "pose", pose }, select(vectors.scale)).bones["shank-l"]!.origin.x;
        return {
          projection: vectors.cases.map((c) => {
            const plan = planOf(patched, c.pose, vectors.scale);
            const extents: Record<string, Extent> = {};
            for (const [id, expected] of Object.entries(c.extents)) {
              const extent = extentOf(plan[id]!);
              expect(extent.minX, `${id} minX`).toBeCloseTo(expected.minX, 5);
              expect(extent.maxX, `${id} maxX`).toBeCloseTo(expected.maxX, 5);
              extents[id] = { minX: round(extent.minX, 4), maxX: round(extent.maxX, 4) };
            }
            const tip = origin(c.pose) - origin("stand");
            expect(tip).toBeCloseTo(c.thighTipTravelM, 5);
            return { pose: c.pose, thighTipTravelM: round(tip, 4), extents };
          }),
        };
      },
      oracle: () => ({
        projection: vectors.cases.map((c) => {
          const extents: Record<string, Extent> = {};
          for (const shape of vectors.shapes) {
            const base = rawSample.rig.bones.find((bone: Raw) => bone.id === shape.bone);
            const D = gain(rawSample, c.pose, shape.bone);
            const rest = at(worldOf(rawSample, "", shape.bone), [0, 0, 0]);
            if (shape.kind === "capsule" && shape.followTip === true) {
              const d0 = travel(rawSample, c.pose, shape.bone, 0);
              const d1 = travel(rawSample, c.pose, shape.bone, 1);
              extents[shape.id] = { minX: round(Math.min(shape.x0 + d0 - shape.r0, shape.x1 + d1 - shape.r1), 4), maxX: round(Math.max(shape.x0 + d0 + shape.r0, shape.x1 + d1 + shape.r1), 4) };
            } else if (shape.kind === "capsule") {
              const centre = vec3.transformMat4(vec3.create(), rest, D)[0]!;
              const half = Math.max(shape.r0, shape.r1) * Math.abs(D[0]!);
              extents[shape.id] = { minX: round(centre - half, 4), maxX: round(centre + half, 4) };
            } else if (shape.kind === "poly") {
              const xs = shape.points.map(([x, y]) => vec3.transformMat4(vec3.create(), [rest[0]! + x, rest[1]!, rest[2]! + y], D)[0]!);
              extents[shape.id] = { minX: round(Math.min(...xs), 4), maxX: round(Math.max(...xs), 4) };
            }
            void base;
          }
          return { pose: c.pose, thighTipTravelM: round(travel(rawSample, c.pose, "thigh-l", 1), 4), extents: Object.fromEntries(Object.keys(c.extents).map((id) => [id, extents[id]!])) };
        }),
      }),
    },
    "plan-drawn-at-every-scale": {
      subject: () => ({
        projection: Object.keys(vectors.catalog.assets).map((id) => {
          const asset = catalogAsset(id);
          return {
            id,
            scales: vectors.catalog.scales.map((scale) => {
              const authored = authoredAt(asset, scale);
              expect(authored.geometry.plan.length, `1:${scale}`).toBeGreaterThan(0);
              const drawn = Object.keys(planOf(asset, asset.presentation.defaultPose, scale)).length;
              expect(drawn).toBe(authored.geometry.plan.length);
              return { scale, drawn };
            }),
          };
        }),
      }),
      oracle: () => ({ projection: Object.keys(vectors.catalog.assets).map((id) => ({ id, scales: vectors.catalog.scales.map((scale) => ({ scale, drawn: rawAsset(id).representations[`${scale}`].geometry.plan.length })) })) }),
    },
    "plan-arm-span": {
      subject: () => {
        const { min, max, assets, pose, bones } = vectors.catalog.armSpanM;
        const rows: Record<string, unknown> = {};
        const measured: Record<string, number[][][]> = {};
        const spans: Record<string, number> = {};
        for (const id of assets) {
          const asset = catalogAsset(id);
          for (const scale of ARMS_SCALES) {
            const arms = Object.values(planOf(asset, pose[id]!, scale)).filter((evaluated) => bones.includes(evaluated.shape.bone));
            const drawn = [...new Set(arms.map((evaluated) => evaluated.shape.bone))].sort();
            expect(drawn, `${id} 1:${scale}: both upper arms are drawn`).toEqual([...bones].sort());
            const span = Math.max(...arms.map((a) => extentOf(a).maxY)) - Math.min(...arms.map((a) => extentOf(a).minY));
            expect(span, `${id} 1:${scale}`).toBeGreaterThan(min);
            expect(span, `${id} 1:${scale}`).toBeLessThan(max);
            rows[`${id}/${scale}`] = { bonesDrawn: drawn, spanInBand: span > min && span < max };
            spans[`${id}/${scale}`] = span;
            measured[`${id}/${scale}`] = arms.flatMap((a) => a.rings.map((ring) => ring.map((p) => [p.x, p.y]!)));
          }
        }
        if (requireTool("uv")) {
          const directory = mkdtempSync(join(tmpdir(), "staffage-plan-span-"));
          try {
            const input = join(directory, "input.json");
            writeFileSync(input, JSON.stringify(measured));
            const reference = JSON.parse(python(join(STAFFAGE_ROOT, "🧪️tests/🧰️support/🐍️oracles/📏️plan-span.py"), "geometry", [input])) as Record<string, { minY: number; maxY: number }>;
            for (const [key, span] of Object.entries(spans)) expect(reference[key]!.maxY - reference[key]!.minY, `${key} (shapely)`).toBeCloseTo(span, 6);
          } finally {
            rmSync(directory, { recursive: true, force: true });
          }
        }
        return { projection: rows };
      },
      oracle: () => {
        const { min, max, assets, pose, bones } = vectors.catalog.armSpanM;
        const rows: Record<string, unknown> = {};
        for (const id of assets) {
          const asset = rawAsset(id);
          const joints = lateralSpan(asset, pose[id]!, bones);
          for (const scale of ARMS_SCALES) rows[`${id}/${scale}`] = { bonesDrawn: [...new Set<string>(asset.representations[`${scale}`].geometry.plan.map((shape: Raw) => shape.bone).filter((bone: string) => bones.includes(bone)))].sort(), spanInBand: joints > min && joints < max };
        }
        return { projection: rows };
      },
    },
    "plan-car-size": {
      subject: () => {
        const { pose, lengthM, widthM } = vectors.catalog.car;
        const asset = catalogAsset("city-car");
        return {
          projection: vectors.catalog.scales.map((scale) => {
            const shell = extentOf(planOf(asset, pose, scale)["body-shell"]!);
            expect(shell.maxX - shell.minX, `1:${scale} length`).toBeGreaterThan(lengthM.min);
            expect(shell.maxX - shell.minX, `1:${scale} length`).toBeLessThan(lengthM.max);
            const all = Object.values(planOf(asset, pose, scale)).map(extentOf);
            const width = Math.max(...all.map((e) => e.maxY)) - Math.min(...all.map((e) => e.minY));
            expect(width, `1:${scale} width`).toBeGreaterThan(widthM.min - 0.2);
            expect(width, `1:${scale} width`).toBeLessThan(widthM.max);
            return { scale, lengthInBand: within(shell.maxX - shell.minX, lengthM), widthInBand: within(width, { min: widthM.min - 0.2, max: widthM.max }) };
          }),
        };
      },
      oracle: () => {
        const { lengthM, widthM } = vectors.catalog.car;
        const asset = rawAsset("city-car");
        return {
          projection: vectors.catalog.scales.map((scale) => {
            const plan: Raw[] = asset.representations[`${scale}`].geometry.plan;
            const shell = rawBox(plan.filter((shape) => shape.id === "body-shell"));
            const all = rawBox(plan);
            return { scale, lengthInBand: within(shell.maxX - shell.minX, lengthM), widthInBand: within(all.maxY - all.minY, { min: widthM.min - 0.2, max: widthM.max }) };
          }),
        };
      },
    },
    "foot-and-shoulders-track-pose": {
      subject: () => {
        const { asset: id, from, to, shape: shoe, minTravelM } = vectors.catalog.stride;
        const asset = catalogAsset(id);
        const authored = authoredAt(asset, 50).geometry.plan.find((s) => s.id === shoe)!;
        const ahead = [from, to].map((pose) => extentOf(planOf(asset, pose, 50)[shoe]!).maxX);
        expect(Math.abs(ahead[0]! - ahead[1]!)).toBeGreaterThan(minTravelM);
        const lean = vectors.catalog.lean;
        const worker = catalogAsset(lean.asset);
        const shoulders = (pose: string) => {
          const drawn = Object.values(planOf(worker, pose, 50)).filter((evaluated) => evaluated.shape.bone === lean.bone);
          expect(drawn.length, `${pose}: plan shapes on ${lean.bone}`).toBeGreaterThan(0);
          return extentOf({ ...drawn[0]!, rings: drawn.flatMap((evaluated) => evaluated.rings) });
        };
        const before = shoulders(lean.from);
        const after = shoulders(lean.to);
        expect(before.minX - after.minX).toBeGreaterThan(lean.minTravelM);
        expect(after.minX).toBeLessThan(before.minX);
        return { projection: { shoeKind: authored.kind, shoeAheadAtContact: ahead[0]! > ahead[1]!, shoeMovesMoreThanMin: Math.abs(ahead[0]! - ahead[1]!) > minTravelM, chestMovesBackwards: after.minX < before.minX, chestMovesMoreThanMin: before.minX - after.minX > lean.minTravelM } };
      },
      oracle: () => {
        const { asset: id, from, to, shape: shoe, minTravelM } = vectors.catalog.stride;
        const walker = rawAsset(id);
        const shoeShape: Raw = walker.representations["50"].geometry.plan.find((s: Raw) => s.id === shoe);
        const front = (pose: string): number => Math.max(...rawPoints(shoeShape).map(([x, y]) => at(worldOf(walker, pose, shoeShape.bone), [x, y, 0])[0]!));
        const lean = vectors.catalog.lean;
        const worker = rawAsset(lean.asset);
        const chest: Raw[] = worker.representations["50"].geometry.plan.filter((s: Raw) => s.bone === lean.bone);
        const back = (pose: string): number => Math.min(...chest.flatMap(rawPoints).map(([x, y]) => at(worldOf(worker, pose, lean.bone), [x, y, 0])[0]!));
        return { projection: { shoeKind: shoeShape.kind, shoeAheadAtContact: front(from) > front(to), shoeMovesMoreThanMin: Math.abs(front(from) - front(to)) > minTravelM, chestMovesBackwards: back(lean.to) < back(lean.from), chestMovesMoreThanMin: back(lean.from) - back(lean.to) > lean.minTravelM } };
      },
    },
    "plan-cast-depth": {
      subject: async () => {
        const root = mkdtempSync(join(tmpdir(), "staffage-plan-"));
        try {
          const indexes = await exportCast(vectors.casts.manifest, Object.keys(vectors.casts.depthM), root);
          return {
            projection: Object.entries(vectors.casts.depthM).map(([id, band]) => {
              const index = indexes.find((candidate) => candidate.cast === id)!;
              const depth = index.boundsM.maxY - index.boundsM.minY;
              expect(depth, id).toBeGreaterThan(band.min);
              expect(depth, id).toBeLessThan(band.max);
              const cast = vectors.casts.manifest.casts[id]!;
              const figure = evaluate(catalogAsset(cast.asset), { kind: "pose", pose: cast.pose }, select(cast.scale)).shapes.elevation.filter((evaluated) => evaluated.shape.role !== "ground").flatMap((evaluated) => evaluated.rings.flat());
              const height = Math.max(...figure.map((p) => p.y)) - Math.min(...figure.map((p) => p.y));
              expect(Math.abs(index.logical.heightM - height), `${id}: heightM is the physical figure height in the side elevation, whatever the viewpoint of the cast`).toBeLessThan(0.01);
              if (index.viewpoint === "plan") expect(Math.abs(index.logical.heightM - depth), `${id}: heightM is the physical figure height, not the plan depth`).toBeGreaterThan(0.15);
              else expect(Math.abs(index.logical.heightM - depth), id).toBeLessThan(0.15);
              return { id, viewpoint: index.viewpoint, depthInBand: within(depth, band), heightIsFigureHeight: true, heightVersusDepth: Math.abs(index.logical.heightM - depth) > 0.15 ? "differs" : "close" };
            }),
          };
        } finally {
          rmSync(root, { recursive: true, force: true });
        }
      },
      oracle: () => ({
        projection: Object.entries(vectors.casts.depthM).map(([id, band]) => {
          const cast = vectors.casts.manifest.casts[id]!;
          const { depth, height, lowerBound } = castOracleDepth(cast);
          const inBand = lowerBound ? depth < band.max + PAPER_SLACK_M : within(depth, { min: band.min - PAPER_SLACK_M, max: band.max + PAPER_SLACK_M });
          return { id, viewpoint: cast.viewpoint, depthInBand: inBand, heightIsFigureHeight: true, heightVersusDepth: Math.abs(height - depth) > 0.15 ? "differs" : "close" };
        }),
      }),
    },
  },
});
