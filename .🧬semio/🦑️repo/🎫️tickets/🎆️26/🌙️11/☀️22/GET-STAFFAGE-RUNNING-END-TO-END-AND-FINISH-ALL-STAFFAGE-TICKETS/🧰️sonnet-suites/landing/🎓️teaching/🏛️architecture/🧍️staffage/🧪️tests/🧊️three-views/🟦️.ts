/** 🧊️ Subject of the three views: the owned evaluator draws every authored representation of every catalog asset in the side (elevation), the front and the top (plan) view for every pose and clip instant, and the three views of the default pose are one object that matches the dimensions.
 *
 * THE REFERENCE is shapely (🐍️.py): it recomputes the extents of the hand-computed vector shapes, of the evaluated rings that this subject hands over as raw bytes and of the catalog documents.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../🧰️support/🧊️three-views/🟦️.ts — the sweep and the consistency rules
 * @see ../../🧫️fixtures/🧊️three-views/🔣️.json — the vectors
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { expect } from "vitest";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Asset, AuthoredRepresentation, Shape, PlanarViewpoint } from "../../🧬️schema/🟦️.ts";
import type { EvaluatedState } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { fixture } from "../🧰️support/🧰️.ts";
import { type Check as Named, claimed } from "../🧰️support/✅️judge/🟦️.ts";
import { type Unit, packCoverageChecks, packUnits } from "../🧰️support/🧩️shards/🟦️.ts";
import { shardFiles } from "./🏭️folders/🟦️.ts";
import budget from "../../🧫️fixtures/🧊️three-views-budget/🔣️.json" with { type: "json" };
import { VIEWS, authoredScales, catalog, catalogIds, consistency, defaultState, extentOf, missingViews, queries, sweep, toleranceM, type Extent } from "../🧰️support/🧊️three-views/🟦️.ts";

type Part = Partial<Extent>;
type Travel = Record<string, { dx: number | string; dy: number | string }>;
type Pose = { pose: string; originTravel: Travel; tipTravel: Travel; liftM?: number };
type Vectors = {
  tolerance: { absoluteM: number; relative: number; cases: { heightM: number; widthM: number; depthM: number; toleranceM: number }[] };
  asset: string;
  scale: number;
  dimensions: { heightM: number; widthM: number; depthM: number };
  bones: Record<string, unknown>;
  poses: Record<string, Pose>;
  shapes: Record<PlanarViewpoint, Shape[]>;
  cases: { name: string; pose: string; extents: Record<string, Part>; views?: Record<string, Part>; heightsM?: Record<string, number>; offsetsM?: { name: string; of: string; edge: keyof Extent; from: string; fromEdge: keyof Extent; valueM: number }[] }[];
  consistency: { pose: string; cases: { name: string; patch: { view: PlanarViewpoint; shape: string; set: Record<string, number> }[]; failing: string[] }[] };
  catalog: { complete: string[]; scales: number[] };
  extentToleranceM: number;
};

const vectors = fixture<Vectors>("🧊️three-views");
const sample = fixture<{ asset: Asset }>("👤️sample-figure").asset;
const select = (denominator: number) => ({ kind: "scale", scale: { denominator } }) as const;

const synthetic = (shapes: Record<PlanarViewpoint, Shape[]>, dimensions = vectors.dimensions): Asset => {
  const authored = sample.representations[String(vectors.scale) as keyof Asset["representations"]] as AuthoredRepresentation;
  const representation: AuthoredRepresentation = { ...authored, geometry: shapes };
  return { ...sample, dimensions: { ...sample.dimensions, ...dimensions }, representations: { ...sample.representations, [String(vectors.scale)]: representation } };
};

const stateOf = (asset: Asset, pose: string): EvaluatedState => evaluate(asset, { kind: "pose", pose }, select(vectors.scale));

function extentsOf(state: EvaluatedState): Record<string, Extent> {
  const out: Record<string, Extent> = {};
  for (const view of VIEWS) for (const evaluated of state.shapes[view]) out[`${view}/${evaluated.shape.id}`] = extentOf([evaluated], true)!;
  return out;
}

const expectPart = (label: string, actual: Extent, expected: Part): void => {
  for (const [edge, value] of Object.entries(expected)) expect(Math.abs(actual[edge as keyof Extent] - value), `${label} ${edge}: ${actual[edge as keyof Extent]} vs ${value}`).toBeLessThanOrEqual(vectors.extentToleranceM);
};


const passed = (check: () => void): true | string => {
  try {
    check();
    return true;
  } catch (error) {
    return String((error as Error).message).slice(0, 400);
  }
};
const json = (value: unknown): string => JSON.stringify(value, (_, item) => (typeof item === "number" && !Number.isFinite(item) ? String(item) : item));
const rounded = (value: number): number => Math.round(value * 1e9) / 1e9;
const EDGES = ["minX", "maxX", "minY", "maxY"] as const;
const within = (a: Extent, b: Extent): boolean => EDGES.every((edge) => Math.abs(a[edge] - b[edge]) <= vectors.extentToleranceM);
const ids = catalogIds();
const poseKeys = Object.keys(vectors.poses);
const unitList: Unit[] = ids.flatMap((id) => authoredScales(catalog([id])[0]!).map((scale) => ({ id: `${id}/${scale}`, seconds: (budget.measured as Readonly<Record<string, number>>)[`${id}/${scale}`] ?? budget.baseSeconds })));
const SHARDS = packUnits(unitList, budget);
const TESTS = fileURLToPath(new URL("..", import.meta.url));
const shardChecks: Named[] = [
  ["lists every authored scale of every catalog asset as one unit, each estimated within the long budget of a case", () => {
    for (const k of ["baseSeconds", "targetSeconds", "budgetSeconds"] as const) expect(budget[k], k).toBeGreaterThan(0);
    expect(budget.targetSeconds).toBeLessThan(budget.budgetSeconds);
    expect(unitList.length).toBeGreaterThanOrEqual(500);
    for (const unit of unitList) expect(unit.seconds, unit.id).toBeLessThanOrEqual(budget.budgetSeconds);
    for (const id of Object.keys(budget.measured)) expect(unitList.some((unit) => unit.id === id), `measured ${id}`).toBe(true);
  }],
  ["has shard case folders that are exactly the files of the one shared definition, one folder per shard", () => {
    for (const n of SHARDS.keys()) for (const [file, text] of Object.entries(shardFiles(n + 1))) expect(readFileSync(join(TESTS, `🧊️three-views-shard-${n + 1}`, file), "utf8"), `shard ${n + 1} ${file}`).toBe(text);
  }],
  ...packCoverageChecks({ units: unitList, shards: SHARDS, budget, tests: TESTS, prefix: "🧊️three-views-shard-" }),
];

const rowOf = (asset: Asset, scale: number, state: EvaluatedState = defaultState(asset, scale)) => {
  return { asset: asset.id, scale, tolerance: toleranceM(asset), dimensions: asset.dimensions, e: extentOf(state.shapes.elevation) ?? null, f: extentOf(state.shapes.front) ?? null, p: extentOf(state.shapes.plan) ?? null };
};

/** 🧩️ The sweep scenarios of shard `index` (from 0) of the {@link SHARDS}: the authored scales (units) of the assets packed by estimated work, so the shards together sweep every scale of every asset once and every shard fits the budget of its own case. */
export const shardScenarios = (index: number) => {
  const mine = new Set(SHARDS[index] ?? []);
  const owned = ids.filter((id) => unitList.some((unit) => mine.has(unit.id) && unit.id.startsWith(`${id}/`)));
  const scalesOf = (asset: Asset): number[] => authoredScales(asset).filter((scale) => mine.has(`${asset.id}/${scale}`));
  return {
  "every-instant": {
    subject: () => {
      const findings: string[] = [];
      const rows: unknown[] = [];
      for (const id of owned) {
        const asset = catalog([id])[0]!;
        for (const scale of scalesOf(asset)) {
          const missing = missingViews(asset, scale);
          const tolerance = toleranceM(asset);
          for (const finding of sweep(asset, scale, (name, state) =>
            rows.push(
              state === undefined
                ? { asset: id, scale, name, missing, error: true }
                : { asset: id, scale, name, missing, tolerance, spread: Object.values(state.bones).some((bone) => Math.abs(bone.offset.abductionDeg) > 1e-9 || Math.abs(bone.offset.twistDeg) > 1e-9), e: extentOf(state.shapes.elevation) ?? null, f: extentOf(state.shapes.front) ?? null, p: extentOf(state.shapes.plan) ?? null },
            ),
          )) findings.push(`${id}/${scale}/${finding.check}`);
        }
      }
      return { projection: [...new Set(findings)].sort(), raw: json(rows) };
    },
  },
  "default-pose-one-object": {
    subject: () => {
      const findings: string[] = [];
      const rows: unknown[] = [];
      for (const id of owned) {
        const asset = catalog([id])[0]!;
        for (const scale of scalesOf(asset)) {
          const state = defaultState(asset, scale);
          for (const finding of consistency(asset, scale, state)) findings.push(`${id}/${scale}/${finding.check}`);
          rows.push(rowOf(asset, scale, state));
        }
      }
      return { projection: [...new Set(findings)].sort(), raw: json(rows) };
    },
  },
  };
};

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "hand-vectors": {
      subject: () => {
        const asset = synthetic(vectors.shapes);
        const cases = Object.fromEntries(
          vectors.cases.map((c) => [
            c.name,
            passed(() => {
              const state = stateOf(asset, vectors.poses[c.pose]!.pose);
              const extents = extentsOf(state);
              for (const [key, part] of Object.entries(c.extents)) expectPart(key, extents[key]!, part);
              for (const [view, part] of Object.entries(c.views ?? {})) expectPart(view, extentOf(state.shapes[view as PlanarViewpoint])!, part);
              for (const [key, height] of Object.entries(c.heightsM ?? {})) expect(Math.abs(extents[key]!.maxY - extents[key]!.minY - height), `${key} height`).toBeLessThanOrEqual(vectors.extentToleranceM);
              for (const offset of c.offsetsM ?? []) expect(Math.abs(extents[offset.of]![offset.edge] - extents[offset.from]![offset.fromEdge] - offset.valueM), offset.name).toBeLessThanOrEqual(vectors.extentToleranceM);
            }),
          ]),
        );
        const lift = passed(() => expect(stateOf(asset, "stand").bones.pelvis!.origin.y).toBeCloseTo(vectors.poses.stand!.liftM!, 5));
        const ground = passed(() => {
          const state = stateOf(asset, "stand");
          for (const view of VIEWS) {
            const found = state.shapes[view].find((evaluated) => evaluated.shape.role === "ground")!;
            const all = extentOf([found, ...state.shapes[view]].filter((evaluated) => evaluated.shape.role !== "ground"))!;
            expect(extentOf(state.shapes[view]), view).toEqual(all);
            expect(extentOf([found]), view).toBeUndefined();
          }
        });
        const rest = Object.fromEntries(poseKeys.map((key) => [key, stateOf(asset, vectors.poses[key]!.pose).bones.pelvis!.origin.y]));
        return { projection: { cases, lift, ground }, raw: json({ lift: rest }) };
      },
    },
    "consistency-rules": {
      subject: () => {
        const tolerance = Object.fromEntries(vectors.tolerance.cases.map(({ heightM, widthM, depthM }) => [`${heightM}x${widthM}x${depthM}`, rounded(toleranceM({ ...sample, dimensions: { heightM, widthM, depthM, massKg: 1 } }))]));
        const cases = Object.fromEntries(
          vectors.consistency.cases.map((c) => {
            const shapes = Object.fromEntries(VIEWS.map((view) => [view, vectors.shapes[view].map((shape) => ({ ...shape, ...Object.assign({}, ...c.patch.filter((p) => p.view === view && p.shape === shape.id).map((p) => p.set)) }))])) as Record<PlanarViewpoint, Shape[]>;
            const trimmed = Object.fromEntries(VIEWS.map((view) => [view, shapes[view].filter((shape) => shape.id === "block" || shape.role === "ground")])) as Record<PlanarViewpoint, Shape[]>;
            return [c.name, consistency(synthetic(trimmed), vectors.scale).map((finding) => finding.check).sort()];
          }),
        );
        const missingFront = passed(() => {
          const findings = sweep(synthetic({ elevation: vectors.shapes.elevation, front: [], plan: vectors.shapes.plan }), vectors.scale);
          expect(findings.filter((finding) => finding.check === "front-missing")).toHaveLength(1);
          expect(findings.filter((finding) => finding.check.endsWith("-empty") || finding.check.endsWith("-bounds"))).toEqual([]);
        });
        const groundOnly = passed(() => expect(sweep(synthetic({ ...vectors.shapes, plan: vectors.shapes.plan.filter((shape) => shape.role === "ground") }), vectors.scale).map((finding) => finding.check)).toContain("plan-missing"));
        return { projection: { tolerance, cases, missingFront, groundOnly } };
      },
    },
    "shapely-extents": {
      subject: () => {
        const asset = synthetic(vectors.shapes);
        const ours: Record<string, Record<string, Extent>> = {};
        const lift: Record<string, number> = {};
        for (const [key, pose] of Object.entries(vectors.poses)) {
          const state = stateOf(asset, pose.pose);
          lift[key] = pose.liftM ?? state.bones.pelvis!.origin.y;
          ours[key] = { ...extentsOf(state), ...Object.fromEntries(VIEWS.map((view) => [view, extentOf(state.shapes[view])!])) };
        }
        const rings: Record<string, number[][][]> = {};
        const catalogOurs: Record<string, Extent | null> = {};
        for (const id of vectors.catalog.complete) {
          const complete = catalog([id]).find((candidate) => candidate.id === id)!;
          for (const scale of authoredScales(complete)) {
            const state = evaluate(complete, { kind: "pose", pose: complete.presentation.defaultPose }, select(scale));
            for (const view of VIEWS) {
              const key = `${id}/${scale}/${view}`;
              const drawn = state.shapes[view].filter((evaluated) => evaluated.shape.role !== "ground");
              rings[key] = drawn.flatMap((evaluated) => evaluated.rings.map((ring) => ring.map((p) => [p.x, p.y])));
              catalogOurs[key] = extentOf(drawn) ?? null;
            }
          }
        }
        const hand: Record<string, boolean> = {};
        for (const c of vectors.cases) for (const [name, part] of Object.entries(c.extents)) hand[`${c.name}/${name}`] = Object.entries(part).every(([edge, value]) => Math.abs(ours[c.pose]![name]![edge as keyof Extent] - value) <= vectors.extentToleranceM);
        const poses = Object.fromEntries(Object.entries(ours).map(([key, extents]) => [key, Object.fromEntries(Object.keys(extents).map((name) => [name, true]))]));
        const ringsOk = Object.fromEntries(Object.entries(catalogOurs).map(([key, extent]) => [key, extent !== null]));
        return { projection: { hand, poses, rings: ringsOk }, raw: json({ lift, ours, rings, catalogOurs }) };
      },
    },
    "authored-views": {
      subject: () => {
        const missing: string[] = [];
        let scales = 0;
        for (const id of ids) {
          const asset = catalog([id])[0]!;
          for (const scale of authoredScales(asset)) {
            scales += 1;
            for (const view of missingViews(asset, scale)) missing.push(`${id}/${scale}/${view}`);
          }
        }
        return { projection: { enoughAssets: ids.length >= 100, enoughScales: scales >= 500, missing } };
      },
    },
    "shards-cover-every-asset-once": { subject: () => ({ projection: claimed(shardChecks) }) },
    "dimensions-read": {
      subject: () => {
        const assets = catalog(vectors.catalog.complete);
        const failing: string[] = [];
        const rows: unknown[] = [];
        for (const asset of assets)
          for (const scale of authoredScales(asset)) {
            const state = defaultState(asset, scale);
            const [e, f, p] = [state.shapes.elevation, state.shapes.front, state.shapes.plan].map((shapes) => extentOf(shapes)!);
            const tolerance = toleranceM(asset);
            const checks: [string, () => void][] = [
              ["elevation-width-close", () => expect(e!.maxX - e!.minX, "elevation x extent = widthM").toBeCloseTo(asset.dimensions.widthM, 1)],
              ["elevation-width", () => expect(Math.abs(e!.maxX - e!.minX - asset.dimensions.widthM)).toBeLessThanOrEqual(tolerance)],
              ["plan-depth", () => expect(Math.abs(p!.maxY - p!.minY - asset.dimensions.depthM), "plan y extent = depthM").toBeLessThanOrEqual(tolerance)],
              ["front-depth", () => expect(Math.abs(f!.maxX - f!.minX - asset.dimensions.depthM), "front x extent = depthM").toBeLessThanOrEqual(tolerance)],
              ["elevation-height", () => expect(Math.abs(e!.maxY - e!.minY - asset.dimensions.heightM), "elevation height = heightM").toBeLessThanOrEqual(tolerance)],
              ["front-height", () => expect(Math.abs(f!.maxY - f!.minY - asset.dimensions.heightM), "front height = heightM").toBeLessThanOrEqual(tolerance)],
            ];
            for (const [check, run] of checks) if (passed(run) !== true) failing.push(`${asset.id}/${scale}/${check}`);
            rows.push(rowOf(asset, scale, state));
          }
        return { projection: { references: assets.map((asset) => asset.id).sort(), failing }, raw: json(rows) };
      },
    },
  },
});
