/** 🌿️ Subject of the depth twin of a bone whose side elevation is a `loft`: the loft counts as the depth twin of its bone, as an authored flat outline of the same silhouette does; the oracle carries the rest outline into the bone frame with gl-matrix.
 *
 * @see ./🥒️.feature — the scenarios
 * @see https://glmatrix.net/docs/module-mat2d.html
 */
import { readFileSync } from "node:fs";
import { glMatrix, mat2d, vec2 } from "gl-matrix";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Asset, AuthoredRepresentation, LoftSection, Shape } from "../../🧬️schema/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { apply, invert, solveRig } from "../../🔨️modules/🦴️rig/🟦️.ts";

glMatrix.setMatrixArrayType(Array);

type Vectors = { scale: number; bone: string; lofts: Record<string, { sections: LoftSection[] }> };
type Rings = readonly (readonly { readonly x: number; readonly y: number }[])[];
type Frame = (matrix: readonly number[], x: number, y: number) => { x: number; y: number };
type Invert = (matrix: readonly number[]) => readonly number[];

const read = (path: string) => JSON.parse(readFileSync(new URL(path, import.meta.url), "utf8"));
const vectors = read("../../🧫️fixtures/🧊️loft-shape/🔣️.json") as Vectors;
const sample = read("../../🧫️fixtures/👤️sample-figure/🔣️.json").asset as Asset;
const key = String(vectors.scale) as keyof Asset["representations"];
const authored = sample.representations[key] as AuthoredRepresentation;
const selector = { kind: "scale", scale: { denominator: vectors.scale } } as const;
const BONES = { front: vectors.bone, plan: "foot-l" } as const;
const VIEWS = ["front", "plan"] as const;

const loftOn = (bone: string): Shape => ({ id: `limb-${bone}`, kind: "loft", bone, role: "body", z: 1, filled: true, tone: 0.5, sections: vectors.lofts.limb!.sections.map((section) => ({ ...section, at: [section.at[0], section.at[1] + 0.2, section.at[2]] })) }) as unknown as Shape;
const markOn = (bone: string): Shape => ({ id: `mark-${bone}`, kind: "poly", bone, role: "body", z: 2, filled: true, closed: true, tone: 0.3, points: [[-0.04, 0.02], [0.04, 0.02], [0.04, 0.4], [-0.04, 0.4]] }) as unknown as Shape;
const lofts = VIEWS.map((view) => loftOn(BONES[view]));
const marks = VIEWS.map((view) => markOn(BONES[view]));

const withViews = (elevation: readonly Shape[], flat: readonly Shape[]): Asset => ({ ...sample, poses: [...sample.poses, { ...sample.poses[0]!, id: "rest-zero", ground: "authored", contacts: [] }], representations: { ...sample.representations, [key]: { ...authored, geometry: { ...authored.geometry, elevation: structuredClone([...elevation]), front: structuredClone([...flat]), plan: structuredClone([...flat]) } } } as Asset["representations"] });

const stroke = (asset: Asset, pose: string, view: (typeof VIEWS)[number]): Rings => evaluate(asset, { kind: "pose", pose }, selector).shapes[view].find((s) => s.shape.id === `mark-${BONES[view]}`)!.rings;
const worst = (a: Rings, b: Rings): number => Math.max(...a.flat().map((p, i) => Math.hypot(p.x - b.flat()[i]!.x, p.y - b.flat()[i]!.y)));

const ownFrame: Frame = (matrix, x, y) => apply(matrix as never, x, y);
const ownInvert: Invert = (matrix) => invert(matrix as never);
const glFrame: Frame = (matrix, x, y) => { const out = vec2.transformMat2d(vec2.create(), vec2.fromValues(x, y), matrix as mat2d); return { x: out[0]!, y: out[1]! }; };
const glInvert: Invert = (matrix) => Array.from(mat2d.invert(mat2d.create(), matrix as mat2d)!);

function run(frame: Frame, inverse: Invert) {
  const asLoft = withViews(lofts, [...lofts, ...marks]);
  const restState = evaluate(asLoft, { kind: "pose", pose: "rest-zero" }, selector);
  const rests = solveRig(asLoft.rig, {}, { x: 0, y: 0, angleDeg: 0 });
  const flatOutlines = VIEWS.map((view) => {
    const bone = BONES[view];
    const outline = restState.shapes.elevation.find((s) => s.shape.id === `limb-${bone}`)!.rings;
    if (outline.length !== 1) throw new Error(`${bone} rest outline has ${outline.length} rings`);
    const toBone = inverse(rests[bone]!);
    return { id: `outline-${bone}`, kind: "poly", bone, role: "body", z: 1, filled: true, closed: true, tone: 0.5, points: outline[0]!.map((p) => { const local = frame(toBone, p.x, p.y); return [local.x, local.y]; }) } as unknown as Shape;
  });
  const asFlat = withViews(flatOutlines, [...lofts, ...marks]);
  const without = withViews([], [...lofts, ...marks]);
  const poses = asLoft.poses.map((p) => p.id);
  return {
    restFrame: Object.fromEntries(Object.values(BONES).map((bone) => [bone, Array.from({ length: 6 }, (_, i) => Math.abs(restState.bones[bone]!.world[i]! - rests[bone]![i]!) <= 1e-12)])),
    alike: VIEWS.map((view) => ({ view, poses: poses.map((pose) => ({ pose, alike: worst(stroke(asLoft, pose, view), stroke(asFlat, pose, view)) <= 1e-9 })) })),
    moved: VIEWS.map((view) => ({ view, moved: Math.max(...poses.map((pose) => worst(stroke(asLoft, pose, view), stroke(without, pose, view)))) > 1e-3 })),
  };
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "rest-frame": { subject: () => ({ projection: run(ownFrame, ownInvert).restFrame }), oracle: () => ({ projection: run(glFrame, glInvert).restFrame }) },
    "flat-outline-alike": { subject: () => ({ projection: run(ownFrame, ownInvert).alike }), oracle: () => ({ projection: run(glFrame, glInvert).alike }) },
    "twin-is-read": { subject: () => ({ projection: run(ownFrame, ownInvert).moved }), oracle: () => ({ projection: run(glFrame, glInvert).moved }) },
  },
});
