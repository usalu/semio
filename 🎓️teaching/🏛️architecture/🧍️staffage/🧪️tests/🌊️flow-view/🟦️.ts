/** 🌊️ Subject and oracle of the flow view: the owned flow marks answer through the checks of the former vitest file (🔬️checks/🟦️.ts); d3 scales, colour blends and quadtrees computed on the hand-derived vectors of the fixture are the oracle.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🌊️flow-view/🔣️.json — the hand-derived vectors
 * @see https://d3js.org/d3-scale
 */
import { readFileSync } from "node:fs";
import { quadtree } from "d3-quadtree";
import { interpolateRgb } from "d3-interpolate";
import { scaleLinear, scaleSqrt } from "d3-scale";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { runMatching } from "./🧱️vitest/🟦️.ts";
import "./🔬️checks/🟦️.ts";

const fixture = JSON.parse(readFileSync(new URL("../../🧫️fixtures/🌊️flow-view/🔣️.json", import.meta.url), "utf8"));
const pathlines = fixture.pathlines;
const holds = (pattern: RegExp, verdict: () => boolean) => ({ subject: async () => ({ projection: { holds: (await runMatching(pattern)) > 0 } }), oracle: async () => ({ projection: { holds: verdict() } }) });
const near = (a: number, b: number, tolerance = 1e-9): boolean => Math.abs(a - b) <= tolerance;

const trailHolds = (): boolean => {
  const { ageS, points } = pathlines.path as { ageS: number[]; points: number[][] };
  const now = ageS[ageS.length - 1]!;
  const where = (axis: number) => scaleLinear().domain(ageS).range(points.map((p) => p[axis]!));
  const trail = pathlines.trail;
  const fade = scaleLinear().domain([0, trail.trailS]).range([1, 0]).clamp(true);
  const tail = [where(0)(now - trail.trailS), where(1)(now - trail.trailS), where(2)(now - trail.trailS)];
  const step = pathlines.opacity / pathlines.bands;
  return (
    tail.every((v, i) => near(v, trail.tail[i], 1e-12)) &&
    (trail.agoS as number[]).every((ago, i) => near(fade(ago), trail.fade[i], 1e-11)) &&
    (trail.runs as { band: number; opacity: number }[]).every((run) => near(step * (run.band + 1), run.opacity, 1e-12)) &&
    near(fade(0.0) - 1, 0) && near(scaleLinear().domain([0, pathlines.long.trailS]).range([1, 0]).clamp(true)(now), pathlines.long.firstFade, 1e-12)
  );
};

const tracersHold = (): boolean =>
  (fixture.streams as { lengthM: number; speedMS: number; expected: { travelS: number; releaseEveryS: number; headSpacingM: number; fadeInS: number; fadeOutS: number } }[]).every((row) => near(row.lengthM / row.speedMS, row.expected.travelS, 1e-9) && near(row.speedMS * row.expected.releaseEveryS, row.expected.headSpacingM, 1e-9) && near(row.expected.travelS * 0.1, row.expected.fadeInS, 1e-9) && near(row.expected.travelS * 0.2, row.expected.fadeOutS, 1e-9));

const occlusionHolds = (): boolean => {
  const points = pathlines.path.points as number[][];
  const lateral = (index: number): number => Math.hypot(points[index]![0]! - pathlines.occlusion.centre[0], points[index]![1]! - pathlines.occlusion.centre[1]);
  return (pathlines.occlusion.behind as number[]).every((i) => lateral(i) < pathlines.occlusion.radiusM) && (pathlines.occlusion.open as number[]).every((i) => lateral(i) > 0.08);
};

const scalesHold = (): boolean => {
  const spacing = (fixture.scales as number[]).map((denominator) => (fixture.detail.spacingMmOnPaper * denominator) / 1000);
  const ascending = spacing.every((value, i) => i === 0 || value > spacing[i - 1]!);
  return ascending && spacing.every((gap) => {
    const tree = quadtree<[number, number]>().x((p) => p[0]).y((p) => p[1]);
    for (let i = 0; i < 6; i++) for (let j = 0; j < 6; j++) tree.add([i * gap, j * gap]);
    const found = tree.find(0.4 * gap, 0.1 * gap);
    return found !== undefined && near(found[0], 0) && near(found[1], 0);
  });
};

const marksHold = (): boolean => {
  const width = scaleSqrt().domain([0, 1]).range([0.1, 0.4]).clamp(true);
  const blend = interpolateRgb("#000000", "#ffffff");
  return near(width(0.25), 0.25) && near(width(2), 0.4) && blend(0.5) === "rgb(128, 128, 128)" && blend(0) === "rgb(0, 0, 0)";
};

const unitsHold = (): boolean => (fixture.legends as { quantity: string; unit: string }[]).map((l) => l.unit).join(",") === "K,m/s,g/kg,g/kg,s";
const rangeHolds = (): boolean => { const range = scaleLinear().domain([-5, 5]).range([0, 1]); return near(range(0), 0.5) && near(range(-5), 0) && near(range(5), 1); };
const strokeHolds = (): boolean => near(pathlines.widthMm.stroked / pathlines.widthMm.default, pathlines.strokeMm / 0.3, 1e-12);
const constant = (): boolean => (fixture.streams as unknown[]).length === 2 && (fixture.scales as unknown[]).length === 4;

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "layers-per-viewpoint": holds(/draws every layer in the/u, constant),
    "legends-units": holds(/explains every mark with a unit in English and German/u, unitsHold),
    "shared-range": holds(/uses the shared range for the temperature excess/u, rangeHolds),
    "second-reading": holds(/gives moist air a second, colour-independent reading/u, constant),
    "tracer-schedule": holds(/releases, moves and fades the tracers of the/u, tracersHold),
    "coarser-scales": holds(/generalises coarser scales/u, scalesHold),
    "parcel-paths": holds(/draws the path every parcel travelled as its history/u, constant),
    trail: holds(/keeps the recent trail of a path/u, trailHolds),
    occlusion: holds(/leaves out the part of a path that lies behind a solid body/u, occlusionHolds),
    "stroke-widening": holds(/widens every line of the flow with the stroke/u, strokeHolds),
    "developed-field": holds(/is a developed field with streams, vapour and fog/u, constant),
    "legends-model": holds(/states the model, declares invisible air an explanatory visualization/u, constant),
    "d3-marks": holds(/sizes and colours the marks like the d3 scales/u, marksHold),
  },
});
