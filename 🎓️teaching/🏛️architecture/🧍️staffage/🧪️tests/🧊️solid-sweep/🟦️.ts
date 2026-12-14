/** 🧊️ Subject of the sweep of an extruded solid: the owned evaluation, resolver and validator against the gl-matrix recomputation and ajv.
 *
 * `sweep` is required: `w` and `v` place the profile in different planes, and a missing or unknown sweep is refused by name (`SolidSweepError` from `evaluate` and the multiview resolver, `solid-sweep` from the semantic validator, a `required` error from ajv) instead of being drawn transposed.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🧊️solid-sweep/🔣️.json — the vectors
 * @see https://glmatrix.net/docs/module-mat4.html
 */
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import { mat4, vec3 } from "gl-matrix";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Asset, AuthoredRepresentation, Shape } from "../../🧬️schema/🟦️.ts";
import { validateAsset } from "../../🔨️modules/🗂️catalog/🟦️.ts";
import { eligibleBones } from "../../🔨️modules/🎨️depiction/🏗️structural-view/🟦️.ts";
import { SolidSweepError, evaluate, shapeDepth } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { resolveViews, type DrawOptions } from "../../🔨️modules/🔭️multiview/🟦️.ts";
import { fixture } from "../🧰️support/🧰️.ts";
import { drawOptions } from "../🧰️support/🔭️multiview-coverage/🟦️.ts";

type Extent = { minX: number; maxX: number; minY: number; maxY: number };
type Sweep = "u" | "v" | "w";
type Vectors = {
  surfaceCarrier: { id: string; lengthM: number; tipSpan: [number, number] };
  scale: number;
  pose: string;
  toleranceM: number;
  bone: string;
  profile: { x: number; y: number; w: number; h: number };
  span: { z0: number; z1: number };
  basis: { u: number[]; v: number[]; w: number[] };
  cases: { name: string; sweep: Sweep; front: Extent; plan: Extent }[];
  lateralRest: { boneZ: number; cases: { sweep: "v" | "w"; front: Extent; plan: Extent }[] };
  depth: { profile: { x: number; y: number; w: number; h: number }; span: { z0: number; z1: number }; toleranceM: number; cases: { sweep: Sweep; front: number; plan: number }[] };
  refused: { name: string; solid: Record<string, unknown> }[];
};

const vectors = fixture<Vectors>("🧊️solid-sweep");
const sample = fixture<{ asset: Asset }>("👤️sample-figure").asset;
const key = String(vectors.scale) as keyof Asset["representations"];
const authored = sample.representations[key] as AuthoredRepresentation;
const schema = JSON.parse(readFileSync(new URL("../../🧬️schema/🔣️.json", import.meta.url), "utf8"));
const EDGES = ["minX", "maxX", "minY", "maxY"] as const;
const SWEEPS: readonly Sweep[] = ["u", "w", "v"];

const slat = (solid: Record<string, unknown>): Shape => ({ id: "slat", kind: "rect", bone: vectors.bone, role: "body", z: 1, filled: true, tone: 0.5, ...vectors.profile, solid }) as unknown as Shape;
const withSlat = (solid: Record<string, unknown>): Asset => ({ ...sample, representations: { ...sample.representations, [key]: { ...authored, geometry: { ...authored.geometry, front: [slat(solid)], plan: [slat(solid)] } } } as Asset["representations"] });
const sweptAsset = (sweep: Sweep): Asset => withSlat({ kind: "extruded", sweep, ...vectors.span });
const atBoneZ = (asset: Asset, boneZ: number): Asset => ({ ...asset, rig: { ...asset.rig, bones: asset.rig.bones.map((bone) => (bone.id === vectors.bone ? { ...bone, z: boneZ } : bone)) } }) as Asset;
const at = (asset: Asset) => evaluate(asset, { kind: "pose", pose: vectors.pose }, { kind: "scale", scale: { denominator: vectors.scale } });
const near = (actual: Extent, expected: Extent, tolerance = vectors.toleranceM): boolean => EDGES.every((edge) => Math.abs(actual[edge] - expected[edge]) <= tolerance);
const extentOf = (points: readonly (readonly number[])[], a: number, b: number): Extent => ({ minX: Math.min(...points.map((p) => p[a]!)), maxX: Math.max(...points.map((p) => p[a]!)), minY: Math.min(...points.map((p) => p[b]!)), maxY: Math.max(...points.map((p) => p[b]!)) });

function measured(asset: Asset): Record<"front" | "plan", Extent> {
  const state = at(asset);
  const origin = state.bones.pelvis!.origin;
  const extent = (view: "front" | "plan"): Extent => {
    const points = state.shapes[view].find((e) => e.shape.id === "slat")!.rings.flat();
    const xs = points.map((p) => p.x - (view === "plan" ? origin.x : 0));
    const ys = points.map((p) => p.y - (view === "front" ? origin.y : 0));
    return { minX: Math.min(...xs), maxX: Math.max(...xs), minY: Math.min(...ys), maxY: Math.max(...ys) };
  };
  return { front: extent("front"), plan: extent("plan") };
}

const frameOf = (boneZ: number): mat4 => {
  const { u, v, w } = vectors.basis;
  return mat4.fromValues(u[0]!, u[1]!, u[2]!, 0, v[0]!, v[1]!, v[2]!, 0, w[0]!, w[1]!, w[2]!, 0, 0, 0, boneZ, 1);
};
const corners = (profile: Vectors["profile"]) => [[profile.x, profile.y], [profile.x + profile.w, profile.y], [profile.x + profile.w, profile.y + profile.h], [profile.x, profile.y + profile.h]] as const;
const swept = (sweep: Sweep, a: number, b: number, c: number): [number, number, number] => (sweep === "u" ? [c, a, b] : sweep === "w" ? [a, b, c] : [a, c, b]);

const carried = (point: [number, number, number], frame: mat4): number[] => vec3.transformMat4([0, 0, 0] as unknown as vec3, point, frame) as unknown as number[];

function glMatrixExtent(sweep: Sweep, boneZ = 0): Record<"front" | "plan", Extent> {
  const frame = frameOf(boneZ);
  const points = [vectors.span.z0, vectors.span.z1].flatMap((c) => corners(vectors.profile).map(([a, b]) => carried(swept(sweep, a, b, sweep === "w" ? c - boneZ : c), frame)));
  return { front: extentOf(points, 2, 1), plan: extentOf(points, 0, 2) };
}

const compared = (found: Record<"front" | "plan", Extent>, vector: Record<"front" | "plan", Extent>) => ({ front: found.front, plan: found.plan, frontEqualsVector: near(found.front, vector.front), planEqualsVector: near(found.plan, vector.plan) });
const ajvOf = () => new Ajv({ strict: true, allErrors: true }).addSchema(schema);
const ajvAsset = () => ajvOf().compile({ $ref: `${schema.$id}#/$defs/Asset` });

function depthOf(sweep: Sweep): { asset: Asset; shape: Shape } {
  const { profile, span } = vectors.depth;
  const shape = { id: "slat", kind: "rect", bone: vectors.bone, role: "body", z: 1, filled: true, tone: 0.5, ...profile, solid: { kind: "extruded", sweep, ...span } } as unknown as Shape;
  return { shape, asset: { ...sample, representations: { ...sample.representations, [key]: { ...authored, geometry: { ...authored.geometry, front: [shape], plan: [shape] } } } as Asset["representations"] } };
}

function glMatrixDepth(sweep: Sweep): { front: number; plan: number } {
  const { profile, span } = vectors.depth;
  const middle = (span.z0 + span.z1) / 2;
  const frame = frameOf(0);
  const points = corners(profile).map(([a, b]) => carried(swept(sweep, a, b, middle), frame));
  return { front: Math.max(...points.map((p) => p[0]!)), plan: Math.max(...points.map((p) => p[1]!)) };
}

function carrier() {
  const { id, lengthM, tipSpan } = vectors.surfaceCarrier;
  const asset = withSlat({ kind: "extruded", sweep: "w", ...vectors.span, zTip: tipSpan });
  const bone = { id, parent: vectors.bone, title: { en: "Surface", de: "Oberfläche" }, x: 0, y: 0, angleDeg: 0, lengthM, joint: { type: "fixed" }, surfaceOnly: true } as const;
  const geometry = (asset.representations[key] as AuthoredRepresentation).geometry;
  const shape = { ...geometry.front[0]!, bone: id };
  const carried: Asset = { ...asset, rig: { ...asset.rig, bones: [...asset.rig.bones, bone] }, representations: { ...asset.representations, [key]: { ...authored, geometry: { ...geometry, front: [shape], plan: [shape] } } } };
  const withChild: Asset = { ...carried, rig: { ...carried.rig, bones: [...carried.rig.bones, { ...bone, id: "invalid-child", parent: id }] } };
  return { id, lengthM, tipSpan, bone, carried, withChild };
}

function taperExtents(): Record<"front" | "plan", Extent> {
  const { lengthM, tipSpan } = vectors.surfaceCarrier;
  const { x, y, w, h } = vectors.profile;
  const points = [x, x + w].flatMap((a) => [y, y + h].flatMap((b) => [vectors.span.z0, vectors.span.z1].map((z, i) => vec3.fromValues(b, -a, z + (a / lengthM) * (tipSpan[i]! - z)) as unknown as number[])));
  return { front: extentOf(points, 2, 1), plan: extentOf(points, 0, 2) };
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "sweep-placements": {
      subject: () => ({ projection: vectors.cases.map((c) => ({ sweep: c.sweep, ...compared(measured(sweptAsset(c.sweep)), c) })) }),
      oracle: () => ({ projection: vectors.cases.map((c) => ({ sweep: c.sweep, ...compared(glMatrixExtent(c.sweep), c) })) }),
    },
    "lateral-rest": {
      subject: () => ({ projection: vectors.lateralRest.cases.map((c) => ({ sweep: c.sweep, ...compared(measured(atBoneZ(sweptAsset(c.sweep), vectors.lateralRest.boneZ)), c) })) }),
      oracle: () => ({ projection: vectors.lateralRest.cases.map((c) => ({ sweep: c.sweep, ...compared(glMatrixExtent(c.sweep, vectors.lateralRest.boneZ), c) })) }),
    },
    "paint-depth": {
      subject: () => ({
        projection: vectors.depth.cases.map((c) => {
          const { asset } = depthOf(c.sweep);
          const state = at(asset);
          const found = { front: shapeDepth(state, state.shapes.front[0]!.shape, "front") - state.bones.pelvis!.origin.x, plan: shapeDepth(state, state.shapes.plan[0]!.shape, "plan") - state.bones.pelvis!.origin.y };
          return { sweep: c.sweep, ...found, frontEqualsVector: Math.abs(found.front - c.front) <= vectors.depth.toleranceM, planEqualsVector: Math.abs(found.plan - c.plan) <= vectors.depth.toleranceM };
        }),
      }),
      oracle: () => ({
        projection: vectors.depth.cases.map((c) => {
          const found = glMatrixDepth(c.sweep);
          return { sweep: c.sweep, ...found, frontEqualsVector: Math.abs(found.front - c.front) <= vectors.depth.toleranceM, planEqualsVector: Math.abs(found.plan - c.plan) <= vectors.depth.toleranceM };
        }),
      }),
    },
    "distinct-sweeps": {
      subject: () => {
        const [w, v] = [measured(sweptAsset("w")), measured(sweptAsset("v"))];
        return { projection: { frontDiffers: Math.abs(w.front.maxX - v.front.maxX) > 0.1, planDiffers: Math.abs(w.plan.maxX - v.plan.maxX) > 0.1 } };
      },
      oracle: () => {
        const [w, v] = [glMatrixExtent("w"), glMatrixExtent("v")];
        return { projection: { frontDiffers: Math.abs(w.front.maxX - v.front.maxX) > 0.1, planDiffers: Math.abs(w.plan.maxX - v.plan.maxX) > 0.1 } };
      },
    },
    "refused-sweeps": {
      subject: () => ({
        projection: {
          refused: vectors.refused.map((c) => {
            const asset = withSlat(c.solid);
            const run = (): unknown => at(asset);
            let named = false;
            let bilingual = false;
            let thrown = false;
            try {
              run();
            } catch (error) {
              thrown = error instanceof SolidSweepError;
              const refusal = error as SolidSweepError;
              named = [refusal.asset, refusal.shape, refusal.viewpoint].join() === [sample.id, "slat", "front"].join();
              bilingual = refusal.reason.en.includes("slat") && refusal.reason.de.includes("slat");
            }
            let resolverRefuses = false;
            try {
              resolveViews(asset, { kind: "pose", pose: vectors.pose }, { kind: "scale", denominator: vectors.scale }, "light-line", drawOptions("light-line", vectors.scale) as DrawOptions);
            } catch (error) {
              resolverRefuses = error instanceof SolidSweepError;
            }
            const issues = validateAsset(asset).filter((issue) => issue.code === "solid-sweep");
            return {
              name: c.name,
              evaluateRefuses: thrown,
              refusalNamesAssetShapeViewpoint: named,
              reasonBilingual: bilingual,
              resolverRefuses,
              validatorReportsAtSweep: issues.length > 0 && issues.every((issue) => issue.path.includes(".solid.sweep") && issue.message.en.length > 0 && issue.message.de.length > 0),
              schemaRejects: !ajvAsset()(asset),
            };
          }),
          orthogonalAccepted: SWEEPS.map((sweep) => ({ sweep, validatorAccepts: validateAsset(sweptAsset(sweep)).filter((issue) => issue.code === "solid-sweep").length === 0 })),
        },
      }),
      oracle: () => {
        const validate = ajvAsset();
        return {
          projection: {
            refused: vectors.refused.map((c) => {
              const refused = !validate(withSlat(c.solid));
              return { name: c.name, evaluateRefuses: refused, refusalNamesAssetShapeViewpoint: refused, reasonBilingual: refused, resolverRefuses: refused, validatorReportsAtSweep: refused, schemaRejects: refused };
            }),
            orthogonalAccepted: SWEEPS.map((sweep) => ({ sweep, validatorAccepts: validate(sweptAsset(sweep)) as boolean })),
          },
        };
      },
    },
    "surface-carrier": {
      subject: () => {
        const c = carrier();
        const members = eligibleBones(c.carried, sample.dimensions.heightM);
        const found = measured(c.carried);
        const expected = taperExtents();
        return {
          projection: {
            boneValid: ajvOf().compile({ $ref: `${schema.$id}#/$defs/Bone` })(c.bone) as boolean,
            parentIsMember: members(vectors.bone),
            carrierIsMember: members(c.id),
            front: found.front,
            plan: found.plan,
            frontEqualsTaper: near(found.front, expected.front),
            planEqualsTaper: near(found.plan, expected.plan),
            childRejected: validateAsset(c.withChild).some((finding) => finding.code === "rig-surface-bone"),
          },
        };
      },
      oracle: () => {
        const c = carrier();
        const expected = taperExtents();
        const surface = (bone: { id: string; surfaceOnly?: boolean }) => bone.surfaceOnly === true;
        const bones: readonly { id: string; parent?: string | null; surfaceOnly?: boolean }[] = c.withChild.rig.bones;
        return {
          projection: {
            boneValid: ajvOf().compile({ $ref: `${schema.$id}#/$defs/Bone` })(c.bone) as boolean,
            parentIsMember: !surface(bones.find((bone) => bone.id === vectors.bone)!),
            carrierIsMember: !surface(bones.find((bone) => bone.id === c.id)!),
            front: expected.front,
            plan: expected.plan,
            frontEqualsTaper: true,
            planEqualsTaper: true,
            childRejected: bones.some((bone) => bone.parent != null && surface(bones.find((other) => other.id === bone.parent)!)),
          },
        };
      },
    },
  },
});
