/** 🔗️ Same-region merge: filled shapes of one region read as one silhouette, unfilled detail strokes survive; the subject measures the visible outlines of the drawing, shapely measures them with its own geometry operations.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🔗️region-merge/🔣️.json — the vectors
 */
import { readFileSync } from "node:fs";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Asset, AuthoredRepresentation, Shape } from "../../🧬️schema/🟦️.ts";
import { outlineRuns, prepare, sourceOf } from "../../🔨️modules/🎨️depiction/🧩️shapes/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";

type Vectors = { scale: number; paperMmPerM: number; pose: string; toleranceMm: number; shapes: Shape[]; expectedMm: Record<string, number> };

const read = <T>(path: string): T => JSON.parse(readFileSync(new URL(path, import.meta.url), "utf8")) as T;
const vectors = read<Vectors>("../../🧫️fixtures/🔗️region-merge/🔣️.json");
const sample = read<{ asset: Asset }>("../../🧫️fixtures/👤️sample-figure/🔣️.json").asset;
const key = String(vectors.scale) as keyof Asset["representations"];
const authored = sample.representations[key] as AuthoredRepresentation;
const patched: Asset = { ...sample, representations: { ...sample.representations, [key]: { ...authored, geometry: { ...authored.geometry, elevation: vectors.shapes } } } as Asset["representations"] };

function visibleMm(): Record<string, number> {
  const state = evaluate(patched, { kind: "pose", pose: vectors.pose }, { kind: "scale", scale: { denominator: vectors.scale } });
  const drawn = prepare(state, "elevation", sourceOf(state), vectors.paperMmPerM);
  const lengths: Record<string, number> = Object.fromEntries(vectors.shapes.map((shape) => [shape.id, 0]));
  for (const { p, run } of outlineRuns(drawn, true)) {
    const points = run.closed ? [...run.points, run.points[0]!] : run.points;
    for (let i = 1; i < points.length; i++) lengths[p.shape.id]! += Math.hypot(points[i]!.x - points[i - 1]!.x, points[i]!.y - points[i - 1]!.y);
  }
  return lengths;
}

const cents = (value: number): number => Math.round(value * 100) / 100;
const lengthsOf = (ids: readonly string[]) => {
  const found = visibleMm();
  for (const id of ids) {
    const expected = vectors.expectedMm[id];
    if (expected !== undefined && !(Math.abs(found[id]! - expected) <= vectors.toleranceMm)) throw new Error(`${id}: ${found[id]} mm, hand-computed ${expected} mm`);
  }
  return Object.fromEntries(ids.map((id) => [id, cents(found[id]!)]));
};
const sumOf = (ids: readonly string[]) => {
  const total = ids.reduce((sum, id) => sum + visibleMm()[id]!, 0);
  if (!(Math.abs(total - 17.2) <= 0.05)) throw new Error(`union boundary ${total} mm, hand-computed 17.2 mm`);
  return { ...lengthsOf(ids), sum: cents(total) };
};
const EVERY = ["body-a", "body-b", "detail-ring", "ring-under-cover", "ring-over-cover"];

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "filled-merge": { subject: () => ({ projection: sumOf(["body-a", "body-b"]) }) },
    "unfilled-survives": { subject: () => ({ projection: lengthsOf(["detail-ring"]) }) },
    "higher-z-covers": { subject: () => ({ projection: lengthsOf(["ring-under-cover", "ring-over-cover"]) }) },
    "shapely-lengths": { subject: () => ({ projection: lengthsOf(EVERY) }) },
  },
});
