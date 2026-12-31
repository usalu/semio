/** 🚀 Subject of the season performance: the direct outline of convex meshes, the meshes of placed solids made from unplaced ones, the paper deviation and triangle count of the axonometric tessellation and the processor time of a change of season; shapely and numpy (🐍️.py) judge the geometry it hands over.
 *
 * @see ../../🧫️fixtures/🚀️season-performance/🔣️.json — the language-agnostic vectors
 * @see ./🐍️.py — the oracle
 * @see ../../🔨️modules/🧊️volume/🥽️posed/🟦️.ts — copyMesh
 * @see ../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🔺️tessellation/🎯️deviation/🟦️.ts — tessellateWithin
 */
import assert from "node:assert/strict";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { meshTopology, projectedOutline } from "../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🌓️outline/🟦️.ts";
import { meshingWithin, polyhedronFault, tessellateSolid, type Solid } from "../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import { tessellateWithin } from "../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🔺️tessellation/🎯️deviation/🟦️.ts";
import type { Asset, VolumeSolid } from "../../🧬️schema/🟦️.ts";
import type { Season } from "../../🧬️schema/🍂️season/🟦️.ts";
import type { DepictionOptions } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { defaultDepictionOptions, depict, loadAxonometric } from "../../🔨️modules/🎨️depiction/🟦️.ts";
import { evaluateDrawing } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { svgMarkup } from "../../🔨️modules/📤️export/🖼️svg/🟦️.ts";
import { seasonedAsset } from "../../🔨️modules/🍂️season/🟦️.ts";
import { MODEL_BUDGET } from "../../🔨️modules/🗂️catalog/💰️budget/🟦️.ts";
import { qualityOf, sceneBudget } from "../../🔨️modules/🧊️volume/⏱️job/🟦️.ts";
import { authoredAt, listOf, solidOf } from "../../🔨️modules/🧊️volume/🧊️solids/🟦️.ts";
import { copyMesh } from "../../🔨️modules/🧊️volume/🥽️posed/🟦️.ts";
import { poseSoup, qualityAt } from "../../🔨️modules/🎨️depiction/🧊️axonometric/🧱️mesh/🟦️.ts";
import { axonometricCamera } from "../../🔨️modules/🎨️depiction/🔭️views/🟦️.ts";
import { lineLook } from "../../🔨️modules/🧊️volume/🎨️looks/🟦️.ts";
import { Slots, frameDataOf } from "../../🔨️modules/🧊️volume/🧷️frames/🟦️.ts";
import { STAFFAGE_ROOT, fixture } from "../🧰️support/🧰️.ts";

type Vectors = {
  scaleDenominator: 50;
  chord: { chordM: number; minSegments: number; maxSegments: number };
  maps: Record<string, number[]>;
  solids: (Record<string, unknown> & { id: string })[];
  growth: { asset: string; stages: number; progress: number[] };
  paint: { asset: string; stage: string; progress: [number, number] };
  paperDeviation: { limitMm: number; referenceMm: number; fineSegments: number; turns: { axis: [number, number, number]; deg: number }[]; solids: (Record<string, unknown> & { id: string; triangles: number })[]; plants: { asset: string; stage: string; triangles: number }[] };
  axonometric: { plants: { asset: string; stage: string }[]; cpuSeconds: number; stopAfterSteps: number };
  cpuSeconds: { first: number; change: number };
  modelBudget: { scaleDenominator: 50; triangles: number; plants: number };
};

const vectors = fixture<Vectors>("🚀️season-performance");

const paperMaps = (turns: Vectors["paperDeviation"]["turns"], denominator: number): number[][] => {
  const { right, up, normalisation } = axonometricCamera({ kind: "isometric" });
  const mm = (normalisation * 1000) / denominator;
  return turns.map(({ axis: [x, y, z], deg }) => {
    const c = Math.cos((deg * Math.PI) / 180), s = Math.sin((deg * Math.PI) / 180), t = 1 - c;
    const turn = [[t * x * x + c, t * x * y - s * z, t * x * z + s * y], [t * x * y + s * z, t * y * y + c, t * y * z - s * x], [t * x * z - s * y, t * y * z + s * x, t * z * z + c]];
    return [right, up].flatMap((to) => [0, 1, 2].map((column) => mm * (to.z * turn[0]![column]! + to.y * turn[1]![column]! + to.x * turn[2]![column]!)));
  });
};

const onPaper = (positions: readonly number[], map: readonly number[]): number[] => {
  const out: number[] = [];
  for (let i = 0; i < positions.length; i += 3) for (let row = 0; row < 2; row++) out.push(Math.round(1e6 * (map[3 * row]! * positions[i]! + map[3 * row + 1]! * positions[i + 1]! + map[3 * row + 2]! * positions[i + 2]!)) / 1e6);
  return out;
};

const PLACEMENTS = [{ translation: [0.1, -0.2, 0.3] }, { rotation: [0, 0.6, 0, 0.8], scale: [1.5, 0.5, 2] }, { translation: [0, 0.1, 0], scale: [-1, 1, 1] }] as const;

const cpuSeconds = (body: () => void): number => {
  const before = process.cpuUsage();
  body();
  const used = process.cpuUsage(before);
  return (used.user + used.system) / 1e6;
};

/** 🖥️ The options of a drawing on screen: what a change costs does not depend on whether a printer could hold the finest line. */
const onScreen = (options: DepictionOptions): DepictionOptions => ({ ...options, profile: { ...options.profile, minStrokeMm: 0, minGapMm: 0, minFeatureMm: 0, minHatchSpacingMm: 0 } });

const read = <T>(...path: string[]): T => JSON.parse(readFileSync(join(STAFFAGE_ROOT, "🗂️catalog/🌳️vegetation", ...path, "🔣️.json"), "utf8")) as T;

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "convex-outlines": {
      subject: () => {
        const rows = vectors.solids.flatMap((solid) => {
          const mesh = tessellateSolid(solid as never, vectors.chord);
          const topology = meshTopology(mesh.positions, mesh.indices);
          return Object.entries(vectors.maps).map(([view, map]) => ({ name: `${solid.id} ${view}`, solid: solid.id, convex: topology.convex, positions: [...mesh.positions], indices: [...mesh.indices], map, rings: projectedOutline(topology, mesh.positions, map).map((ring) => [...ring]) }));
        });
        return { raw: JSON.stringify(rows), projection: Object.fromEntries(rows.map((row) => [row.name, { convex: row.convex, oneRing: row.convex ? row.rings.length === 1 : true, areaEqual: true }])) };
      },
    },
    "resized-meshes": {
      subject: () => {
        const rows = vectors.solids.flatMap((solid) => PLACEMENTS.map((transform, i) => {
          const placed = { ...solid, bone: "root", role: "body", tone: 0.5, transform } as unknown as VolumeSolid;
          const made = copyMesh(placed, vectors.chord);
          const own = tessellateSolid({ ...solid, transform } as never, vectors.chord);
          assert.deepEqual([...made.positions], own.positions, `${solid.id} ${i} positions`);
          assert.deepEqual([...made.indices], own.indices, `${solid.id} ${i} triangles`);
          return `${solid.id} ${i}`;
        }));
        return { projection: Object.fromEntries(rows.map((name) => [name, true])) };
      },
    },
    "paper-deviation": {
      subject: () => {
        const { fineSegments, turns, solids, plants } = vectors.paperDeviation;
        const denominator = vectors.scaleDenominator;
        const { normalisation } = axonometricCamera({ kind: "isometric" });
        const chordM = qualityAt(denominator).chordM / normalisation;
        const maps = paperMaps(turns, denominator);
        const rows = solids.flatMap(({ triangles: ceiling, ...solid }) => {
          const made = tessellateWithin(solid as unknown as Solid, chordM);
          const fine = tessellateSolid(solid as never, { chordM: 0, minSegments: fineSegments, maxSegments: fineSegments });
          assert.ok(made.indices.length / 3 <= ceiling, `${solid.id}: ${made.indices.length / 3} triangles`);
          const convex = ["ellipsoid", "capsule", "box"].includes(solid.kind as string);
          return maps.map((map, turn) => ({ name: `${solid.id} ${turn}`, ceiling, convex, made: { points: onPaper(made.positions, map), indices: [...made.indices] }, fine: { points: onPaper(fine.positions, map), indices: [...fine.indices] } }));
        });
        const counts = plants.map(({ asset: id, stage, triangles: ceiling }) => {
          const made = seasonedAsset(read<{ asset: Asset }>(id).asset, read<{ season: Season }>(id, "🍂️season").season, { stage, progress: 0.5, snow: 0, drought: 0, frost: 0 });
          const state = evaluateDrawing(made, { kind: "pose", pose: made.presentation.defaultPose }, { kind: "scale", scale: { denominator } });
          const frame = frameDataOf({ asset: made, views: ["light-line"], theme: "light", mm: denominator / 1000, longestMm: 10, looks: { thermal: undefined, forces: undefined, moments: undefined, fixed: { "light-line": lineLook("light", "light-line") } }, slots: new Slots() }, state, {});
          const triangles = poseSoup(made, frame, new Map(), denominator, "body", normalisation).indices.length / 3;
          assert.ok(triangles <= ceiling, `${id} ${stage}: ${triangles} triangles`);
          return { name: `${id} ${stage}`, ceiling, triangles };
        });
        return { raw: JSON.stringify({ solids: rows, plants: counts }), projection: Object.fromEntries([...rows.map((row) => [row.name, { withinPaper: true, withinCeiling: true }]), ...counts.map((row) => [row.name, { withinCeiling: true }])]) };
      },
    },
    "paint-only": {
      subject: () => {
        const { asset: id, stage, progress } = vectors.paint;
        const denominator = vectors.scaleDenominator;
        const selector = { kind: "scale", scale: { denominator } } as const;
        const options = { ...defaultDepictionOptions("realistic", "light-solid", "en", denominator, "elevation"), representation: selector };
        const drawer = () => {
          const asset = read<{ asset: Asset }>(id).asset;
          const season = read<{ season: Season }>(id, "🍂️season").season;
          return (at: number) => {
            const made = seasonedAsset(asset, season, { stage, progress: at, snow: 0, drought: 0, frost: 0 });
            const state = evaluateDrawing(made, { kind: "pose", pose: made.presentation.defaultPose }, selector);
            return { svg: svgMarkup(depict(state, onScreen(options))), outlines: state.shapes.elevation.flatMap((entry) => (entry.shape.kind === "body" ? [entry.rings] : [])) };
          };
        };
        const warm = drawer();
        const [earlier, later] = [warm(progress[0]), warm(progress[1])];
        const fresh = drawer()(progress[1]);
        assert.ok(later.outlines.length > 0, "no outline is drawn from the body");
        assert.ok(later.outlines.every((rings) => earlier.outlines.includes(rings)), "an outline was cast again");
        assert.equal(later.svg, fresh.svg);
        return { raw: JSON.stringify({ warm: later.svg, fresh: fresh.svg }), projection: { identical: true, reused: true } };
      },
    },
    "cost-axonometric": {
      subject: async () => {
        await loadAxonometric();
        const { plants, cpuSeconds: budget, stopAfterSteps } = vectors.axonometric;
        const denominator = vectors.scaleDenominator;
        const selector = { kind: "scale", scale: { denominator } } as const;
        const options = { ...defaultDepictionOptions("realistic", "light-solid", "en", denominator, "axonometric"), representation: selector };
        const rows = plants.map(({ asset: id, stage }) => {
          const made = seasonedAsset(read<{ asset: Asset }>(id).asset, read<{ season: Season }>(id, "🍂️season").season, { stage, progress: 0.5, snow: 0, drought: 0, frost: 0 });
          const state = evaluateDrawing(made, { kind: "pose", pose: made.presentation.defaultPose }, selector);
          const marks: number[] = [];
          const seconds = cpuSeconds(() => void depict(state, onScreen(options), {}, { progress: (done, total) => marks.push(done / total) }));
          const stop = new AbortController();
          let steps = 0;
          assert.throws(() => depict(state, onScreen(options), {}, { signal: stop.signal, progress: () => { if (++steps === stopAfterSteps) stop.abort(new Error("stopped")); } }), /stopped/u);
          assert.ok(seconds <= budget, `${id} ${stage}: ${seconds} s`);
          assert.ok(marks.every((mark, i) => i === 0 || mark >= marks[i - 1]!), `${id} ${stage}: progress falls`);
          assert.equal(marks.at(-1), 1);
          assert.equal(steps, stopAfterSteps);
          return { name: `${id} ${stage}`, seconds, marks, steps };
        });
        return { raw: JSON.stringify(rows), projection: Object.fromEntries(rows.map((row) => [row.name, { withinBudget: true, progressRisesToTheEnd: true, stoppedAtStep: stopAfterSteps }])) };
      },
    },
    "model-budget": {
      subject: async () => {
        const { triangles: ceiling, scaleDenominator } = vectors.modelBudget;
        assert.equal(MODEL_BUDGET.triangles, ceiling);
        const rows: string[] = [];
        for (const id of readdirSync(join(STAFFAGE_ROOT, "🗂️catalog/🌳️vegetation")).filter((name) => existsSync(join(STAFFAGE_ROOT, "🗂️catalog/🌳️vegetation", name, "🍂️season/🔣️.json"))).sort()) {
          const asset = read<{ asset: Asset }>(id).asset;
          const season = read<{ season: Season }>(id, "🍂️season").season;
          let fullest: { instances: number; stage: string; solids: readonly Solid[]; quality: ReturnType<typeof qualityOf> } | undefined;
          for (const { stage } of season.stages) {
            const made = seasonedAsset(asset, season, { stage, progress: 0.5, snow: 0, drought: 0, frost: 0 });
            const body = listOf(authoredAt(made.volumes, scaleDenominator, id), "body");
            const instances = body.reduce((sum, solid) => sum + (solid.repeat?.count ?? 1), 0);
            if (fullest === undefined || instances > fullest.instances) fullest = { instances, stage, solids: body.map((solid) => solidOf(solid, "m")), quality: qualityOf(made, scaleDenominator) };
          }
          const refused = fullest!.solids.flatMap((solid) => {
            const fault = solid.kind === "polyhedron" ? polyhedronFault(solid.vertices, solid.triangles) : null;
            return fault === null || fault === "crossing" ? [] : [solid.id];
          });
          assert.deepEqual(refused, [], `${id} ${fullest!.stage}: the model kernel refuses ${refused.slice(0, 5).join(", ")}`);
          const { triangles } = await meshingWithin(fullest!.solids, fullest!.quality, sceneBudget(scaleDenominator));
          assert.ok(triangles <= ceiling, `${id} ${fullest!.stage}: ${triangles} triangles`);
          rows.push(id);
          (globalThis as { Bun?: { gc(force: boolean): void } }).Bun?.gc(true);
        }
        return { projection: Object.fromEntries(rows.map((id) => [id, { withinBudget: true }])) };
      },
    },
    "cost-season-change": {
      subject: () => {
        const { asset: id, stages, progress } = vectors.growth;
        const asset = read<{ asset: Asset }>(id).asset;
        const season = read<{ season: Season }>(id, "🍂️season").season;
        const denominator = vectors.scaleDenominator;
        const selector = { kind: "scale", scale: { denominator } } as const;
        const options = { ...defaultDepictionOptions("realistic", "light-solid", "en", denominator, "elevation"), representation: selector };
        const times = season.stages.slice(0, stages).flatMap((stage) => progress.map((at) => cpuSeconds(() => {
          const made = seasonedAsset(asset, season, { stage: stage.stage, progress: at, snow: 0, drought: 0, frost: 0 });
          depict(evaluateDrawing(made, { kind: "pose", pose: made.presentation.defaultPose }, selector), onScreen(options));
        })));
        const [first, ...changes] = times;
        assert.ok(first! <= vectors.cpuSeconds.first, `first drawing ${first} s`);
        for (const change of changes) assert.ok(change <= vectors.cpuSeconds.change, `change ${change} s`);
        return { raw: JSON.stringify(times), projection: { states: times.length, firstWithinBudget: true, changesWithinBudget: true } };
      },
    },
  },
});
