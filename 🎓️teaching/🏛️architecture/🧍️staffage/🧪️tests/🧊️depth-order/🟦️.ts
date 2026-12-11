/** 🧊️ Subject of the depth order: shapes of a pose are painted by their physical depth where a pose reverses it against the rest pose; shapely (🐍️.py) derives the paint orders as the oracle.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🧊️depth-order/🔣️.json — the vectors
 * @see https://shapely.readthedocs.io
 */
import { readFileSync } from "node:fs";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Asset, AuthoredRepresentation, PlanarViewpoint, Shape } from "../../🧬️schema/🟦️.ts";
import { prepare, sourceOf } from "../../🔨️modules/🎨️depiction/🧩️shapes/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";

type Vectors = {
  scale: number;
  paperMmPerM: number;
  shapes: Record<PlanarViewpoint, Shape[]>;
  worldAngleDeg: Record<string, Record<string, number>>;
  spread: { pose: string; abductionDeg: number; bone: string };
  cases: { name: string; pose: string; order: Partial<Record<PlanarViewpoint, string[]>> }[];
};

const read = (path: string) => JSON.parse(readFileSync(new URL(path, import.meta.url), "utf8"));
const vectors = read("../../🧫️fixtures/🧊️depth-order/🔣️.json") as Vectors;
const sample = read("../../🧫️fixtures/👤️sample-figure/🔣️.json").asset as Asset;
const key = String(vectors.scale) as keyof Asset["representations"];
const authored = sample.representations[key] as AuthoredRepresentation;
const patched: Asset = {
  ...sample,
  poses: [...sample.poses, { ...sample.poses[0]!, id: vectors.spread.pose, bones: { [vectors.spread.bone]: { abductionDeg: vectors.spread.abductionDeg } } } as Asset["poses"][number]],
  representations: { ...sample.representations, [key]: { ...authored, geometry: vectors.shapes } } as Asset["representations"],
};

const stateOf = (pose: string) => evaluate(patched, { kind: "pose", pose }, { kind: "scale", scale: { denominator: vectors.scale } });
const paintOrder = (pose: string, viewpoint: PlanarViewpoint): string[] => {
  const state = stateOf(pose);
  return prepare(state, viewpoint, sourceOf(state), vectors.paperMmPerM).map((drawn) => drawn.shape.id);
};
const orders = (pose: string, views: readonly PlanarViewpoint[]) => Object.fromEntries(views.map((view) => [view, paintOrder(pose, view)]));
const POSES = Object.keys(vectors.worldAngleDeg.pelvis!);

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "at-rest": { subject: () => ({ projection: { derived: orders("stand", ["front", "plan"]), stated: orders("stand", ["elevation", "front", "plan"]) } }) },
    "stride-pose": { subject: () => ({ projection: { derived: orders("stride-left-forward", ["front", "plan"]), stated: orders("stride-left-forward", ["elevation", "front", "plan"]) } }) },
    "spread-thigh": {
      subject: () => ({ projection: { offsetDeg: stateOf(vectors.spread.pose).bones[vectors.spread.bone]!.offset.abductionDeg, elevation: paintOrder(vectors.spread.pose, "elevation") } }),
    },
    "shapely-orders": { subject: () => ({ projection: Object.fromEntries(POSES.map((pose) => [pose, orders(pose, ["front", "plan"])])) }) },
  },
});
