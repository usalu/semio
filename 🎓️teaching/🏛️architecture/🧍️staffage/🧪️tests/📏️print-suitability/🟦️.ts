/** 📏️ Subject of the measured print suitability: strokes, hatch spacing, feature widths, gaps and negative-space slivers measured by `measureSuitability`; the oracle (🐍️.py) is shapely, which builds the inked paper geometry of the axis-aligned rectangles and measures its exact distances.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ./🐍️.py — the shapely oracle
 * @see ../../🗂️catalog/🖨️print-profiles/🔣️.json — the profiles
 */
import { strict as assert } from "node:assert";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { fixture } from "../🧰️support/🧰️.ts";
import type { ArchitecturalDrawing, Asset, AuthoredRepresentation, Shape } from "../../🧬️schema/🟦️.ts";
import { DEFAULT_PRINT_PROFILE, measureSuitability } from "../../🔨️modules/🖨️representation/🟦️.ts";
import type { DrawingOptions } from "../../🔨️modules/🎨️depiction/🟦️.ts";
import { defaultDepictionOptions, depictDrawing } from "../../🔨️modules/🎨️depiction/🟦️.ts";
import { planOf } from "../../🔨️modules/🎨️depiction/🏛️drawing/🟦️.ts";
import { validateDrawings } from "../../🔨️modules/🗂️catalog/🟦️.ts";
import type { Violation } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { defaultShapes, rolesAssetWith } from "../../🧫️fixtures/🧱️synthetic-figure/🟦️.ts";

const rect = (id: string, x: number, w: number, h = 0.5, role: Shape["role"] = "body", extra: Partial<Shape> = {}): Shape => ({ kind: "rect", id, bone: "ground", role, z: 0, filled: true, tone: 0.5, x, y: 0, w, h, ...extra }) as Shape;
const measure = (denominator: number, shapes: readonly Shape[], change: (rep: AuthoredRepresentation) => AuthoredRepresentation = (rep) => rep) => {
  const asset = rolesAssetWith((d) => (d === denominator ? shapes : defaultShapes()), (rep) => (rep.denominator === denominator ? change(rep) : rep));
  return measureSuitability(asset, asset.representations[`${denominator}` as "100"] as AuthoredRepresentation, denominator, DEFAULT_PRINT_PROFILE);
};
const printed = (denominator: number, shapes: readonly Shape[]) => {
  const asset = rolesAssetWith((d) => (d === 50 ? shapes : defaultShapes()));
  return measureSuitability(asset, asset.representations[50] as AuthoredRepresentation, denominator, DEFAULT_PRINT_PROFILE);
};
type PaneDrawings = { denominator: 100; penMm: number; openDxM: number; drawings: { id: string; rects: { id: string; bone: string; z: number; x: number; y: number; w: number; h: number }[] }[] };
const paneAsset = (vectors: PaneDrawings): Asset => {
  const drawings = vectors.drawings.map((drawing): ArchitecturalDrawing => ({ id: drawing.id, kind: "floor-plan", title: { en: drawing.id, de: drawing.id }, viewpoint: "plan", facing: "forward", geometry: drawing.rects.map((r) => rect(r.id, r.x, r.w, r.h, "body", { bone: r.bone, z: r.z, y: r.y, penMm: vectors.penMm })) }));
  const asset = rolesAssetWith(() => defaultShapes(), (rep) => (rep.denominator === vectors.denominator ? { ...rep, drawings } : rep));
  const leaf = { id: "leaf", parent: "ground", title: { en: "Leaf", de: "Flügel" }, x: 0, y: 0, angleDeg: 0, lengthM: 0, joint: { type: "prismatic" as const, axisDeg: 0 } };
  const open = { ...asset.poses[0]!, id: "open", bones: { leaf: { dx: vectors.openDxM } } };
  return { ...asset, rig: { ...asset.rig, bones: [...asset.rig.bones, leaf] }, poses: [...asset.poses, open] };
};
const round = (value: number, digits = 4): number => Number(value.toFixed(digits));
const ofCheck = (violations: readonly Violation[], check: Violation["check"]): Violation[] => violations.filter((violation) => violation.check === check);
const names = (violations: readonly Violation[]): string[][] => violations.map((violation) => [...violation.shapes]);

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "well-separated-shapes-pass": {
      subject: () => ({
        projection: [500, 200, 100, 50].map((denominator) => {
          const result = measure(denominator, [rect("a", 0, 0.25, 1.8), rect("b", 0.5, 0.25), rect("c", 1, 0.25, 0.5, "detail")]);
          return { denominator, violations: names(result.violations), suitable: result.suitable };
        }),
      }),
    },
    "shared-print-boundary": {
      subject: () => {
        type Drawing = { band: 100 | 200; id: string; widthM: number; inkWidthMm: number };
        const { sharedBoundary: edge } = fixture<{ sharedBoundary: { denominator: number; penMm: number; drawings: Drawing[] } }>("🕳️valid-range-coverage");
        const asset = rolesAssetWith((denominator) => {
          const drawing = edge.drawings.find((d) => d.band === denominator);
          return drawing ? [rect(drawing.id, 0, drawing.widthM, 0.5, "body", { penMm: edge.penMm })] : defaultShapes();
        });
        const drawings = edge.drawings.map((drawing) => {
          const rep = asset.representations[drawing.band] as AuthoredRepresentation;
          const features = ofCheck(measureSuitability(asset, rep, edge.denominator, DEFAULT_PRINT_PROFILE).violations, "feature");
          return { id: drawing.id, features: names(features), measuredMm: round(features[0]!.measuredMm, 6) };
        });
        const fine = asset.representations[100] as AuthoredRepresentation;
        const coarse = asset.representations[200] as AuthoredRepresentation;
        const measured = measureSuitability(asset, { ...fine, geometry: coarse.geometry }, edge.denominator, DEFAULT_PRINT_PROFILE);
        assert.equal(asset.representations[100], fine);
        return { projection: { drawings, replaced: names(ofCheck(measured.violations, "feature")) } };
      },
    },
    "touching-and-overlapping-ink-joins": {
      subject: () => ({
        projection: {
          touching: names(ofCheck(measure(50, [rect("a", 0, 0.25), rect("b", 0.25, 0.25)]).violations, "gap")),
          overlapping: names(ofCheck(measure(50, [rect("a", 0, 0.25), rect("b", 0.2575, 0.25)]).violations, "gap")),
        },
      }),
    },
    "zero-ink-gap-is-a-join": {
      subject: () => {
        const joins = [20, 25, 30, 40, 50, 60, 75, 100, 125, 150, 200, 250, 300, 500].flatMap((denominator) =>
          [0.25, 0.3, 0.1, 0.7].map((first) => {
            const pen = 0.5;
            const second = first + (pen * denominator) / 1000;
            const result = printed(denominator, [rect("a", 0, first, 0.5, "body", { penMm: pen }), rect("b", second, 0.25, 0.5, "body", { penMm: pen })]);
            return { denominator, first, gaps: names(ofCheck(result.violations, "gap")) };
          }),
        );
        const reported = [20, 50, 100, 500].map((denominator) => {
          const pen = 0.5;
          const second = 0.25 + ((pen + 0.02) * denominator) / 1000;
          const gaps = ofCheck(printed(denominator, [rect("a", 0, 0.25, 0.5, "body", { penMm: pen }), rect("b", second, 0.25, 0.5, "body", { penMm: pen })]).violations, "gap");
          return { denominator, gaps: names(gaps), measuredMm: round(gaps[0]!.measuredMm, 6) };
        });
        return { projection: { joins, reported } };
      },
    },
    "white-gap-between-shapes": {
      subject: () => {
        const result = measure(500, [rect("a", 0, 0.25), rect("b", 0.38, 0.25, 0.5, "detail")]);
        const gap = result.violations.find((v) => v.check === "gap" && v.shapes.includes("a") && v.shapes.includes("b"))!;
        return { projection: { shapes: [...gap.shapes].sort(), measuredMm: round(gap.measuredMm, 3), requiredMm: gap.requiredMm, located: gap.at !== undefined } };
      },
    },
    "negative-space-sliver": {
      subject: () => {
        const u: Shape = { kind: "poly", id: "u", bone: "ground", role: "body", z: 0, filled: true, tone: 0.5, closed: true, points: [[0, 0], [0.3, 0], [0.3, 0.5], [0.166, 0.5], [0.166, 0.05], [0.134, 0.05], [0.134, 0.5], [0, 0.5]] } as Shape;
        const sliver = measure(50, [u]).violations.find((v) => v.shapes[0] === "negative-space")!;
        const wide: Shape = { ...u, points: [[0, 0], [0.3, 0], [0.3, 0.5], [0.2, 0.5], [0.2, 0.05], [0.1, 0.05], [0.1, 0.5], [0, 0.5]] } as Shape;
        return { projection: { belowMinimum: sliver.measuredMm < DEFAULT_PRINT_PROFILE.minGapMm, xMm: Math.round(sliver.at!.xMm), wide: names(ofCheck(measure(50, [wide]).violations, "gap")) } };
      },
    },
    "thin-parts-pens-and-hatches": {
      subject: () => {
        const result = measure(500, [rect("sliver", 0, 0.05, 1), rect("hatched", 1, 0.5, 0.5, "body", { hatch: "h" })], (rep) => ({ ...rep, pens: { ...rep.pens, body: 0.05 }, hatches: [{ id: "h", title: { en: "h", de: "h" }, pattern: "lines", angleDeg: 45, spacingMm: 0.2, penMm: 0.1 }] }));
        const first = (check: Violation["check"]) => result.violations.find((v) => v.check === check)!;
        return { projection: { checks: [...new Set(result.violations.map((v) => v.check))].sort(), featureMm: round(first("feature").measuredMm, 3), hatchMm: first("hatch").measuredMm, minStrokeMm: result.minStrokeMm } };
      },
    },
    "drawing-measured-at-rest": {
      subject: () => {
        const vectors = fixture<PaneDrawings>("🏛️drawing-print");
        const asset = paneAsset(vectors);
        const options = defaultDepictionOptions("realistic", "dark-line", "en", vectors.denominator) as DrawingOptions;
        const drawn = vectors.drawings.map(({ id }) => {
          try { depictDrawing(asset, vectors.denominator, id, options); return true; } catch { return false; }
        });
        const findings = validateDrawings(asset, DEFAULT_PRINT_PROFILE).map((issue) => ({ code: issue.code, drawing: issue.data!["drawing"], shapes: issue.data!["shapes"] }));
        const allPoses = vectors.drawings.map(({ id }) => {
          const twin = planOf(asset, vectors.denominator, id).asset;
          return names(ofCheck(measureSuitability(twin, twin.representations[vectors.denominator] as AuthoredRepresentation, vectors.denominator, DEFAULT_PRINT_PROFILE).violations, "feature"));
        });
        return { projection: { findings, drawn, allPoses } };
      },
    },
    "stripped-geometry-is-refused": {
      subject: () => {
        const strip = (rep: AuthoredRepresentation): AuthoredRepresentation => ({ ...rep, geometry: { elevation: rep.geometry.elevation } as AuthoredRepresentation["geometry"] });
        let refuses = false;
        try { measure(100, [rect("a", 0, 0.25, 1.8)], strip); } catch { refuses = true; }
        return { projection: { refuses } };
      },
    },
  },
});
