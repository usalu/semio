/** 🙈️ Subject of the visible feature width: the owned print check measures what is visible after depth ordering, and shapely (🐍️.py: difference of the shape and the union of its covers, then the opening criterion) is the oracle.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🙈️visible-feature/🔣️.json — the vectors
 */
import assert from "node:assert/strict";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Asset, AuthoredRepresentation, PrintProfile } from "../../🧬️schema/🟦️.ts";
import type { Ring } from "../../🔨️modules/🎨️depiction/📐️geometry/🟦️.ts";
import { PRINT_PROFILES, featureWidthMm, measureSuitability, visibleFeatureWidthMm } from "../../🔨️modules/🖨️representation/🟦️.ts";
import { fixture } from "../🧰️support/🧰️.ts";

type Case = { name: string; rings: Ring[]; covers: { penMm: number; rings: Ring[] }[]; widthMm: number | null };
type Placed = { id: string; z: number; penMm: number; rect: [number, number, number, number] };
type Vectors = { minFeatureMm: number; relativeTolerance: number; absoluteToleranceMm: number; cases: Case[]; monotone: string[]; covered: { scale: 100; strip: Placed; covers: Placed[] } };

const vectors = fixture<Vectors>("🙈️visible-feature");
const tolerance = (expected: number): number => Math.max(vectors.relativeTolerance * expected, vectors.absoluteToleranceMm);
const measured = (c: Case): number | null => visibleFeatureWidthMm(c.rings, c.covers, vectors.minFeatureMm)?.widthMm ?? null;
const byName = (name: string): Case => vectors.cases.find((c) => c.name === name)!;
const within = (actual: number | null, expected: number | null): boolean => (expected === null ? actual === null : actual !== null && Math.abs(actual - expected) <= tolerance(expected));

const sample = fixture<{ asset: Asset }>("👤️sample-figure").asset;
const profile = PRINT_PROFILES.profiles.find((candidate) => candidate.id === PRINT_PROFILES.defaultProfile) as PrintProfile;
const withBar = (bar: Record<string, unknown>): ReturnType<typeof measureSuitability> => {
  const asset: Asset = structuredClone(sample);
  const representation = asset.representations["100"] as AuthoredRepresentation;
  (representation.geometry.elevation as unknown as unknown[]).push({ id: "bar", bone: "torso", role: "body", z: 2.9, filled: true, tone: 0.5, kind: "rect", penMm: 0.1, region: "torso", material: "cotton-clothing", ...bar });
  return measureSuitability(asset, representation, 100, profile);
};
const flagged = (result: ReturnType<typeof measureSuitability>): boolean => result.violations.some((violation) => violation.check === "feature" && violation.shapes.includes("bar"));

const placed = (copy: Asset, shapes: readonly Placed[]): ReturnType<typeof measureSuitability> => {
  const representation = copy.representations[`${vectors.covered.scale}`] as AuthoredRepresentation;
  for (const { id, z, penMm, rect: [x, y, w, h] } of shapes) (representation.geometry.elevation as unknown as unknown[]).push({ id, bone: "torso", role: "body", z, filled: true, tone: 0.5, kind: "rect", penMm, region: "torso", material: "cotton-clothing", x, y, w, h });
  return measureSuitability(copy, representation, vectors.covered.scale, profile);
};
const strip = (shapes: readonly Placed[]) => placed(structuredClone(sample), shapes).violations.find((violation) => violation.check === "feature" && violation.shapes.includes(vectors.covered.strip.id));

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "vector-widths": { subject: () => ({ projection: Object.fromEntries(vectors.cases.map((c) => [c.name, within(measured(c), c.widthMm)])) }) },
    "plain-width": {
      subject: () => {
        const c = byName("a thin bar with no occluder");
        assert.ok(Math.abs(measured(c)! - featureWidthMm(c.rings, vectors.minFeatureMm)) <= 1e-9);
        return { projection: { agrees: within(measured(c), c.widthMm) } };
      },
    },
    "widening": {
      subject: () => {
        const widths = vectors.monotone.map((name) => measured(byName(name))!);
        return { projection: { matchesBars: vectors.monotone.map((name, i) => within(widths[i]!, byName(name).widthMm)), strictlyIncreasing: widths.every((width, i) => i === 0 || width > widths[i - 1]! + 0.01) } };
      },
    },
    "hidden-bar-whole": {
      subject: () => {
        const c = byName("a thin bar completely behind a body");
        return { projection: { belowMinimum: featureWidthMm(c.rings, vectors.minFeatureMm) < vectors.minFeatureMm } };
      },
    },
    "covering-shape": {
      subject: () => {
        const found = strip([vectors.covered.strip, ...vectors.covered.covers])!;
        return { projection: { alone: strip([vectors.covered.strip]) !== undefined, coveredBy: found.coveredBy, measuredUm: Math.round(found.measuredMm * 100) * 10 } };
      },
    },
    "suitability-depth-order": {
      subject: () => ({
        projection: {
          behindTorso: flagged(withBar({ x: 0.1, y: -0.02, w: 0.2, h: 0.0003 })),
          stickingOut: flagged(withBar({ x: 0.2, y: 0, w: 0.003, h: 0.3 })),
          inFront: flagged(withBar({ z: 9, x: 0.1, y: -0.02, w: 0.2, h: 0.0003 })),
        },
      }),
    },
  },
});
