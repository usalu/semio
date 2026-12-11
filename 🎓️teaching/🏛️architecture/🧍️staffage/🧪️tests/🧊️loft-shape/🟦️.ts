/** 🧵️ Subject of the `loft` shape: superelliptic sections in the frame of a bone, carried by the full 3D frame of the bone and drawn as one body in the side elevation, the front elevation and the plan. The oracle (🐍️.py) is numpy and scipy for the section frames, shapely for the outlines and python-jsonschema for the schema.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🧊️loft-shape/🔣️.json — the vectors
 * @see https://docs.scipy.org/doc/scipy/reference/generated/scipy.spatial.transform.Rotation.html
 */
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Asset, AuthoredRepresentation, LoftSection, ScaleDenominator, Shape, VolumeSolid } from "../../🧬️schema/🟦️.ts";
import { validateAsset } from "../../🔨️modules/🗂️catalog/🟦️.ts";
import { smallestDimension, thinnestDrawn } from "../../🔨️modules/🗂️catalog/🧊️volumes/🧱️rules/🟦️.ts";
import { copyMesh } from "../../🔨️modules/🧊️volume/🥽️posed/🟦️.ts";
import { LoftInPaperUnitsError, evaluate, loftRings, shapeDepth } from "../../🔨️modules/🧮️evaluation/🟦️.ts";

type View = "elevation" | "front" | "plan";
type Extent = { minX: number; maxX: number; minY: number; maxY: number };
type Vectors = {
  scale: number;
  bone: string;
  segments: number;
  lofts: Record<string, { sections: LoftSection[] }>;
  cases: { name: string; pose: string; basis: Record<"u" | "v" | "w", number[]>; extents: Record<string, Record<View, Extent>>; depth: Record<string, { front: number; plan: number }> }[];
  refused: { name: string; code: string; schema: boolean; geometry: Record<string, unknown> }[];
};

const VIEWS = ["elevation", "front", "plan"] as const;
const EDGES = ["minX", "maxX", "minY", "maxY"] as const;
const DISTANCE = 0.02;
const AREA = 10;
const read = (path: string) => JSON.parse(readFileSync(new URL(path, import.meta.url), "utf8"));
const vectors = read("../../🧫️fixtures/🧊️loft-shape/🔣️.json") as Vectors;
const sample = read("../../🧫️fixtures/👤️sample-figure/🔣️.json").asset as Asset;
const schema = read("../../🧬️schema/🔣️.json");
const key = String(vectors.scale) as keyof Asset["representations"];
const authored = sample.representations[key] as AuthoredRepresentation;
const selector = { kind: "scale", scale: { denominator: vectors.scale } } as const;

const loft = (id: string, geometry: Record<string, unknown>): Shape => ({ id, kind: "loft", bone: vectors.bone, role: "body", z: 1, filled: true, tone: 0.5, ...geometry }) as unknown as Shape;
const withShapes = (shapes: readonly Shape[]): Asset => ({ ...sample, representations: { ...sample.representations, [key]: { ...authored, geometry: { ...authored.geometry, elevation: [...shapes], front: [...shapes], plan: [...shapes] } } } as Asset["representations"] });
const lofts = Object.entries(vectors.lofts).map(([id, geometry]) => loft(id, geometry));
const patched = withShapes(lofts);

const extentOf = (points: readonly { x: number; y: number }[], dx: number, dy: number): Extent => ({ minX: Math.min(...points.map((p) => p.x)) - dx, maxX: Math.max(...points.map((p) => p.x)) - dx, minY: Math.min(...points.map((p) => p.y)) - dy, maxY: Math.max(...points.map((p) => p.y)) - dy });
const areaOf = (rings: readonly (readonly { x: number; y: number }[])[]): number => rings.reduce((sum, ring) => sum + Math.abs(ring.reduce((a, p, i) => a + p.x * ring[(i + 1) % ring.length]!.y - ring[(i + 1) % ring.length]!.x * p.y, 0)) / 2, 0);

function measured(asset: Asset, pose: string): Record<string, Record<View, Extent & { area: number; rings: number }>> {
  const state = evaluate(asset, { kind: "pose", pose }, selector);
  const origin = state.bones.pelvis!.origin;
  const out: Record<string, Record<View, Extent & { area: number; rings: number }>> = {};
  for (const view of VIEWS)
    for (const evaluated of state.shapes[view]) {
      const rings = evaluated.rings;
      (out[evaluated.shape.id] ??= {} as Record<View, Extent & { area: number; rings: number }>)[view] = { ...extentOf(rings.flat(), view === "front" ? 0 : origin.x, view === "plan" ? 0 : origin.y), area: areaOf(rings), rings: rings.length };
    }
  return out;
}

const edges = (extent: Extent, factor = 1) => Object.fromEntries(EDGES.map((edge) => [edge, extent[edge] * factor + 0]));
const near = (a: Extent, b: Extent): boolean => EDGES.every((edge) => Math.abs(a[edge] - b[edge]) <= 1e-9);

const directions: number[][] = [];
for (let i = 0; i < 7; i++) for (let j = 0; j < 12; j++) directions.push([Math.cos((Math.PI * i) / 6), Math.sin((Math.PI * i) / 6) * Math.cos((Math.PI * j) / 6), Math.sin((Math.PI * i) / 6) * Math.sin((Math.PI * j) / 6)]);

const ajv = new Ajv({ strict: true, allErrors: true });
ajv.addSchema(schema);
const conforms = ajv.compile({ $ref: `${schema.$id}#/$defs/Asset` });

const tapered = (): readonly LoftSection[] => {
  const sections = vectors.lofts.limb!.sections;
  return [...sections, { ...sections.at(-1)!, at: [sections.at(-1)!.at[0] + 0.002, sections.at(-1)!.at[1], sections.at(-1)!.at[2]] as const, rx: 0.0001, ry: 0.0001 }] as readonly LoftSection[];
};
const solidOf = (id: string, sections: readonly LoftSection[]): VolumeSolid => ({ id, kind: "loft", bone: vectors.bone, material: sample.materials[0]!.id, role: "body", tone: 0.5, sections, capStart: true, capEnd: true }) as unknown as VolumeSolid;

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "hand-vectors": {
      subject: () => ({
        projection: {
          extents: vectors.cases.map((c) => { const found = measured(patched, c.pose); return { pose: c.pose, lofts: Object.fromEntries(Object.keys(c.extents).map((id) => [id, Object.fromEntries(VIEWS.map((view) => [view, edges(found[id]![view])]))])) }; }),
          outlines: vectors.cases.map((c) => Object.values(measured(patched, c.pose)).flatMap((views) => VIEWS.map((view) => views[view].rings))),
          points: { counts: loftRings(lofts[0] as Extract<Shape, { kind: "loft" }>).map((ring) => ring.length), first: loftRings(lofts[0] as Extract<Shape, { kind: "loft" }>)[0]![0]!.map((value) => value + 0) },
        },
      }),
    },
    "section-frames": {
      subject: () => ({
        projection: Object.fromEntries(Object.entries(vectors.lofts).map(([id, geometry]) => {
          const { positions } = copyMesh(solidOf(id, geometry.sections), { chordM: 0.0001, minSegments: 64, maxSegments: 128 });
          const rings = loftRings(loft(id, geometry) as Extract<Shape, { kind: "loft" }>).flat();
          return [id, {
            kernel: directions.map((d) => { let best = -Infinity; for (let k = 0; k < positions.length; k += 3) best = Math.max(best, positions[k]! * d[0]! + positions[k + 1]! * d[1]! + positions[k + 2]! * d[2]!); return best * DISTANCE + 0; }),
            drawn: directions.map((d) => Math.max(...rings.map((p) => p[0] * d[0]! + p[1] * d[1]! + p[2] * d[2]!)) * DISTANCE + 0),
          }];
        })),
      }),
    },
    "analytic-extents": {
      subject: () => ({ projection: vectors.cases.map((c) => { const found = measured(patched, c.pose); return { pose: c.pose, views: Object.fromEntries(VIEWS.map((view) => [view, edges(found.limb![view], DISTANCE)])) }; }) }),
    },
    "shapely-hulls": {
      subject: () => ({
        projection: vectors.cases.map((c) => { const found = measured(patched, c.pose); return { pose: c.pose, lofts: Object.fromEntries(Object.keys(vectors.lofts).map((id) => [id, Object.fromEntries(VIEWS.map((view) => [view, { ...edges(found[id]![view]), area: found[id]![view].area * AREA }]))])) }; }),
      }),
    },
    "one-body": {
      subject: () => ({
        projection: sample.poses.map((pose) => {
          const state = evaluate(patched, { kind: "pose", pose: pose.id }, selector);
          return { pose: pose.id, lofts: Object.fromEntries(Object.keys(vectors.lofts).map((id) => {
            const [elevation, front, plan] = VIEWS.map((view) => extentOf(state.shapes[view].find((evaluated) => evaluated.shape.id === id)!.rings.flat(), 0, 0));
            return [id, {
              height: Math.abs(elevation!.minY - front!.minY) + Math.abs(elevation!.maxY - front!.maxY) <= 1e-9,
              forward: Math.abs(elevation!.minX - plan!.minX) + Math.abs(elevation!.maxX - plan!.maxX) <= 1e-9,
              lateral: Math.abs(front!.minX - plan!.minY) + Math.abs(front!.maxX - plan!.maxY) <= 1e-9,
            }];
          })) };
        }),
      }),
    },
    "skinned-rigid": {
      subject: () => {
        const skinned = withShapes([loft("limb", { ...vectors.lofts.limb, weights: [{ bone: vectors.bone, weight: 1 }] })]);
        return { projection: vectors.cases.map((c) => { const [rigid, bound] = [measured(patched, c.pose), measured(skinned, c.pose)]; return { pose: c.pose, views: Object.fromEntries(VIEWS.map((view) => [view, near(bound.limb![view], rigid.limb![view])])) }; }) };
      },
    },
    "nearest-depth": {
      subject: () => ({
        projection: vectors.cases.map((c) => {
          const state = evaluate(patched, { kind: "pose", pose: c.pose }, selector);
          const origin = state.bones.pelvis!.origin;
          return { pose: c.pose, depth: Object.fromEntries(Object.keys(c.depth).map((id) => [id, { front: shapeDepth(state, state.shapes.front.find((evaluated) => evaluated.shape.id === id)!.shape, "front") - origin.x, plan: shapeDepth(state, state.shapes.plan.find((evaluated) => evaluated.shape.id === id)!.shape, "plan") - origin.y }])) };
        }),
      }),
    },
    "drawn-width": {
      subject: () => {
        const solid = solidOf("limb", tapered());
        const drawn = thinnestDrawn(withShapes([loft("limb", { sections: tapered() })]), vectors.scale as ScaleDenominator).get(vectors.bone)!;
        return { projection: { smallest: smallestDimension(solid), drawnWithin: drawn <= smallestDimension(solid) + 1e-9 && drawn >= 0.9 * smallestDimension(solid) } };
      },
    },
    "lofts-accepted": {
      subject: () => ({ projection: { schemaValid: conforms(patched) as boolean, loftFindings: validateAsset(patched).filter((issue) => issue.code.startsWith("loft-") || issue.code === "shape-field").length } }),
    },
    "refused-lofts": {
      subject: () => ({
        projection: vectors.refused.map((c) => {
          const asset = withShapes([loft("limb", c.geometry)]);
          const issues = validateAsset(asset).filter((issue) => issue.code === c.code);
          const sound = issues.length > 0 && issues.every((issue) => issue.path.includes(".geometry.") && issue.message.en.length > 0 && issue.message.de.length > 0);
          return { name: c.name, code: sound ? c.code : null, schemaValid: conforms(asset) as boolean };
        }),
      }),
    },
    "paper-units": {
      subject: () => {
        const shape = { ...loft("limb", vectors.lofts.limb!), bone: sample.rig.root } as Shape;
        const asset = { ...sample, symbols: [{ ...sample.symbols[0]!, id: "loft-symbol", units: "paper-mm", geometry: { elevation: [shape], front: [shape], plan: [shape] } }] } as unknown as Asset;
        const run = (): unknown => evaluate(asset, { kind: "pose", pose: "stand" }, { kind: "symbol", symbol: "loft-symbol" });
        let refusal: LoftInPaperUnitsError | undefined;
        try { run(); } catch (error) { if (error instanceof LoftInPaperUnitsError) refusal = error; }
        return { projection: { throws: refusal !== undefined, asset: refusal?.asset, shape: refusal?.shape, english: refusal?.reason.en.includes("limb"), german: refusal?.reason.de.includes("limb"), issue: validateAsset(asset).some((issue) => issue.code === "loft-in-paper-symbol") } };
      },
    },
  },
});
