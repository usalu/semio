/** 🔬️ Subject of the feature width: the owned raster measure of the minimum feature width of a small filled shape and the suitability verdict that follows the measured representation, answered next to shapely (🐍️.py).
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🔬️feature-width/🔣️.json — the vectors
 */
import { readFileSync } from "node:fs";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Asset, AuthoredRepresentation, PrintProfile } from "../../🧬️schema/🟦️.ts";
import { PRINT_PROFILES, measureSuitability } from "../../🔨️modules/🖨️representation/🟦️.ts";
import { featureWidthMm, releaseMeasureScratch } from "../../🔨️modules/🖨️representation/📐️measure/🟦️.ts";

type Case = { name: string; rings: { x: number; y: number }[][]; widthMm: number; oracle: "erosion" | "opening" };
type Vectors = { minFeatureMm: number; relativeTolerance: number; absoluteToleranceMm: number; cases: Case[]; monotone: string[] };

const read = (path: string) => JSON.parse(readFileSync(new URL(path, import.meta.url), "utf8"));
const vectors = read("../../🧫️fixtures/🔬️feature-width/🔣️.json") as Vectors;
const tolerance = (expected: number): number => Math.max(vectors.relativeTolerance * expected, vectors.absoluteToleranceMm);
const byName = (name: string): Case => vectors.cases.find((c) => c.name === name)!;
const measured = (c: Case): number => featureWidthMm(c.rings, vectors.minFeatureMm);
const verdicts = (cases: readonly Case[]) => cases.map((c) => ({ name: c.name, withinTolerance: Math.abs(measured(c) - c.widthMm) <= tolerance(c.widthMm) }));

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "small-shapes": { subject: () => ({ projection: verdicts(vectors.cases.filter((c) => c.oracle === "erosion")) }) },
    "thin-finger": { subject: () => ({ projection: verdicts(vectors.cases.filter((c) => c.oracle === "opening")) }) },
    "widths-grow": {
      subject: () => {
        const widths = vectors.monotone.map((name) => measured(byName(name)));
        return { projection: vectors.monotone.map((name, i) => ({ name, increasing: i === 0 || widths[i]! > widths[i - 1]! + 0.01 })) };
      },
    },
    "scratch-reuse": {
      subject: () => {
        const cases = vectors.cases.slice(0, 8);
        const first = cases.map((c) => featureWidthMm(c.rings, vectors.minFeatureMm, 1e-9));
        const reversed = [...cases].reverse().map((c) => featureWidthMm(c.rings, vectors.minFeatureMm, 1e-9)).reverse();
        releaseMeasureScratch();
        const fresh = cases.map((c) => featureWidthMm(c.rings, vectors.minFeatureMm, 1e-9));
        return { projection: { reversedEqualsFirst: JSON.stringify(reversed) === JSON.stringify(first), freshEqualsFirst: JSON.stringify(fresh) === JSON.stringify(first) } };
      },
    },
    "suitability-follows": {
      subject: () => {
        const asset: Asset = structuredClone(read("../../🧫️fixtures/👤️sample-figure/🔣️.json").asset);
        const profile = PRINT_PROFILES.profiles.find((candidate) => candidate.id === PRINT_PROFILES.defaultProfile) as PrintProfile;
        const representation = asset.representations["100"] as AuthoredRepresentation;
        const flags = () => measureSuitability(asset, representation, 100, profile).violations.some((violation) => violation.check === "feature" && violation.shapes.includes("sliver"));
        const first = flags();
        (representation.geometry.elevation as unknown as unknown[]).push({ id: "sliver", bone: "pelvis", role: "body", z: 9, filled: true, tone: 0.5, kind: "rect", x: 0, y: 0, w: 0.2, h: 0.0003, penMm: 0.1 });
        return { projection: { firstFlagsSliver: first, secondFlagsSliver: flags() } };
      },
    },
  },
});
