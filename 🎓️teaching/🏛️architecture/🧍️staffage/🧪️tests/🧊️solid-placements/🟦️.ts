/** 🧊️ Subject of the solid placements: front and plan shapes that are revolved (axisymmetric, or elliptic through `lateralScale`) or extruded (laterally prismatic) solids of their bone-local profile, placed with the full bone transform. Shapely (🐍️.py) is the oracle.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🧊️solid-placements/🔣️.json — the vectors
 */
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Asset, AuthoredRepresentation, Shape } from "../../🧬️schema/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { fixture } from "../🧰️support/🧰️.ts";

type Extent = { minX: number; maxX: number; minY: number; maxY: number };
type View = "front" | "plan";
type Vectors = {
  asset: string;
  scale: number;
  toleranceM: number;
  ovalToleranceM: number;
  bones: unknown;
  shapes: { front: Shape[]; plan: Shape[] };
  cases: { name: string; pose: string; front: Record<string, Extent>; plan: Record<string, Extent> }[];
};

const vectors = fixture<Vectors>("🧊️solid-placements");
const sample = fixture<{ asset: Asset }>("👤️sample-figure").asset;
const key = String(vectors.scale) as keyof Asset["representations"];
const authored = sample.representations[key] as AuthoredRepresentation;
const patched: Asset = { ...sample, representations: { ...sample.representations, [key]: { ...authored, geometry: { ...authored.geometry, ...vectors.shapes } } } as Asset["representations"] };
const toleranceFor = (id: string): number => (id.endsWith("crown") ? vectors.ovalToleranceM : vectors.toleranceM);
const EDGES = ["minX", "maxX", "minY", "maxY"] as const;
const VIEWS: readonly View[] = ["front", "plan"];

function measured(pose: string): Record<View, Record<string, Extent>> {
  const state = evaluate(patched, { kind: "pose", pose }, { kind: "scale", scale: { denominator: vectors.scale } });
  const origin = state.bones.pelvis!.origin;
  const out = { front: {} as Record<string, Extent>, plan: {} as Record<string, Extent> };
  for (const view of VIEWS)
    for (const id of vectors.shapes[view].map((shape) => shape.id)) {
      const points = state.shapes[view].find((evaluated) => evaluated.shape.id === id)!.rings.flat();
      const xs = points.map((p) => p.x - (view === "plan" ? origin.x : 0));
      const ys = points.map((p) => p.y - (view === "front" ? origin.y : 0));
      out[view][id] = { minX: Math.min(...xs), maxX: Math.max(...xs), minY: Math.min(...ys), maxY: Math.max(...ys) };
    }
  return out;
}

const within = (actual: Extent, expected: Extent, tolerance: number): boolean => EDGES.every((edge) => Math.abs(actual[edge] - expected[edge]) <= tolerance);
const ratio = (value: number): number => Math.round(value * 1000) / 1000;
const width = (extent: Extent): number => extent.maxX - extent.minX;

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "hand-computed-vectors": {
      subject: () => ({
        projection: vectors.cases.flatMap((c) => {
          const found = measured(c.pose);
          return VIEWS.flatMap((view) => Object.entries(c[view]).map(([id, extent]) => ({ pose: c.pose, view, id, withinTolerance: within(found[view][id]!, extent, toleranceFor(id)) })));
        }),
      }),
    },
    "elliptic-revolution": {
      subject: () => ({
        projection: vectors.cases.map((c) => {
          const found = measured(c.pose);
          return {
            pose: c.pose,
            frontWidthRatio: ratio(width(found.front.oval!) / width(found.front.canopy!)),
            halfDistanceRatio: ratio(found.front["oval-half"]!.minX / found.front.half!.minX),
            planSideReachRatio: ratio((found.plan["oval-crown"]!.maxY - found.plan["oval-crown"]!.minY) / (found.plan.crown!.maxY - found.plan.crown!.minY)),
          };
        }),
      }),
    },
    "shapely-extents": {
      subject: () => ({ projection: Object.fromEntries(vectors.cases.map((c) => [c.pose, measured(c.pose)])) }),
    },
  },
});
