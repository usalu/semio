/** 🌿️ The `body` shape: named body solids of the volume of its scale, carried by the frames that pose them and drawn as the union of what they cast in the side elevation, the front elevation and the plan.
 *
 * THE REFERENCES are shapely with numpy (🐍️.py: the union of the hulls of the projected solids, placed by the hand-written basis of the bone) and python-jsonschema for the schema; the posed solids of the silhouette guard are judged by the subject against their own triangles; the numbers of the vectors are hand-computed.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🧊️body-shape/🔣️.json — the vectors
 */
import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { tessellateSolid } from "../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import type { Asset, AuthoredRepresentation, AuthoredVolume, Shape, VolumeSolid } from "../../🧬️schema/🟦️.ts";
import { validateAsset } from "../../🔨️modules/🗂️catalog/🟦️.ts";
import { project, worldSolids } from "../../🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
import { compareRepresentations } from "../../🔨️modules/🖨️representation/🟦️.ts";
import { BodyShapeError, evaluate, restShapeDepth, shapeDepth } from "../../🔨️modules/🧮️evaluation/🟦️.ts";

type View = "elevation" | "front" | "plan";
type Extent = { minX: number; maxX: number; minY: number; maxY: number };
type Measure = Extent & { area: number; rings: number };
type Vectors = {
  scale: number;
  bone: string;
  toleranceM: number;
  areaToleranceM2: number;
  solids: VolumeSolid[];
  shapes: Record<string, string[]>;
  cases: { name: string; pose: string; basis: Record<"u" | "v" | "w", number[]>; extents: Record<string, Record<View, Extent>>; areas: Record<string, Partial<Record<View, number>>>; rings: Record<string, Partial<Record<View, number>>>; depth: Record<string, { front: number; plan: number }> }[];
  twig: { radius: number; segments: number; at: [number, number, number][] };
  refused: { name: string; code: string; schema: boolean; geometry: Record<string, unknown> }[];
};

const VIEWS = ["elevation", "front", "plan"] as const;
const read = (path: string) => JSON.parse(readFileSync(new URL(path, import.meta.url), "utf8"));
const vectors = read("../../🧫️fixtures/🧊️body-shape/🔣️.json") as Vectors;
const sample = (read("../../🧫️fixtures/👤️sample-figure/🔣️.json") as { asset: Asset }).asset;
const key = String(vectors.scale) as keyof Asset["representations"];
const authored = sample.representations[key] as AuthoredRepresentation;
const volume = sample.volumes[key] as AuthoredVolume;
const selector = { kind: "scale", scale: { denominator: vectors.scale } } as const;

const body = (id: string, geometry: Record<string, unknown>): Shape => ({ id, kind: "body", bone: vectors.bone, role: "body", z: 1, filled: true, tone: 0.5, ...geometry }) as unknown as Shape;
const withShapes = (shapes: readonly Shape[], solids: readonly VolumeSolid[] = vectors.solids): Asset => ({ ...sample, volumes: { ...sample.volumes, [key]: { ...volume, body: [...volume.body, ...solids] } } as Asset["volumes"], representations: { ...sample.representations, [key]: { ...authored, geometry: { ...authored.geometry, elevation: [...shapes], front: [...shapes], plan: [...shapes] } } } as Asset["representations"] });
const bodies = Object.entries(vectors.shapes).map(([id, of]) => body(id, { of }));
const patched = withShapes(bodies);

const signedArea = (ring: readonly { x: number; y: number }[]): number => ring.reduce((sum, p, i) => sum + p.x * ring[(i + 1) % ring.length]!.y - ring[(i + 1) % ring.length]!.x * p.y, 0) / 2;
const extentOf = (points: readonly { x: number; y: number }[], dx: number, dy: number): Extent => ({ minX: Math.min(...points.map((p) => p.x)) - dx, maxX: Math.max(...points.map((p) => p.x)) - dx, minY: Math.min(...points.map((p) => p.y)) - dy, maxY: Math.max(...points.map((p) => p.y)) - dy });

function measured(asset: Asset, pose: string, relative = true): Record<string, Record<View, Measure>> {
  const state = evaluate(asset, { kind: "pose", pose }, selector);
  const origin = relative ? state.bones.pelvis!.origin : { x: 0, y: 0 };
  const out: Record<string, Record<View, Measure>> = {};
  for (const view of VIEWS)
    for (const { shape, rings } of state.shapes[view]) (out[shape.id] ??= {} as Record<View, Measure>)[view] = { ...extentOf(rings.flat(), view === "front" ? 0 : origin.x, view === "plan" ? 0 : origin.y), area: rings.reduce((sum, ring) => sum + signedArea(ring), 0), rings: rings.length };
  return out;
}

const within = (label: string, gap: number, tolerance: number): void => assert.ok(gap <= tolerance, `${label}: ${gap} exceeds ${tolerance}`);
const expectExtent = (label: string, actual: Extent, expected: Extent, tolerance: number): void => {
  for (const edge of ["minX", "maxX", "minY", "maxY"] as const) within(`${label} ${edge}`, Math.abs(actual[edge] - expected[edge]), tolerance);
};
const round = (value: number): number => Math.round(value * 1e6) / 1e6 + 0;
const edges = (extent: Extent): number[] => [extent.minX, extent.maxX, extent.minY, extent.maxY].map(round);
const rigid = Object.entries(vectors.shapes).filter(([, of]) => of.every((id) => vectors.solids.find((solid) => solid.id === id)!.weights === undefined)).map(([id]) => id);

/** 🛡️ The posed solids the silhouette guard reads, as projected triangles: their box and whether a point lies in one of them. */
function guardBody(asset: Asset, pose: string, ids: readonly string[], view: View): { readonly extent: Extent; readonly holds: (x: number, y: number) => boolean } {
  const state = evaluate(asset, { kind: "pose", pose }, selector);
  const triangles: { x: number; y: number }[][] = [];
  for (const solid of worldSolids(asset, state.bones, vectors.scale)) {
    if (!ids.includes(solid.id)) continue;
    for (let t = 0; t < solid.indices.length; t += 3) triangles.push([0, 1, 2].map((k) => project(view, solid.positions[3 * solid.indices[t + k]!]!, solid.positions[3 * solid.indices[t + k]! + 1]!, solid.positions[3 * solid.indices[t + k]! + 2]!)));
  }
  const side = (a: { x: number; y: number }, b: { x: number; y: number }, x: number, y: number): number => (b.x - a.x) * (y - a.y) - (b.y - a.y) * (x - a.x);
  const holds = (x: number, y: number): boolean => triangles.some(([a, b, c]) => {
    const [p, q, r] = [side(a!, b!, x, y), side(b!, c!, x, y), side(c!, a!, x, y)];
    return (p > 0 && q > 0 && r > 0) || (p < 0 && q < 0 && r < 0);
  });
  return { extent: extentOf(triangles.flat(), 0, 0), holds };
}

/** 🎯️ Whether a point lies inside rings painted even-odd. */
function painted(rings: readonly (readonly { x: number; y: number }[])[], x: number, y: number): boolean {
  let odd = false;
  for (const ring of rings)
    for (let i = 0, k = ring.length - 1; i < ring.length; k = i++) {
      const [a, b] = [ring[k]!, ring[i]!];
      if (a.y > y !== b.y > y && x < ((b.x - a.x) * (y - a.y)) / (b.y - a.y) + a.x) odd = !odd;
    }
  return odd;
}

const schema = read("../../🧬️schema/🔣️.json");
const ajv = new Ajv({ strict: true, allErrors: true });
ajv.addSchema(schema);
const conforms = ajv.compile({ $ref: `${schema.$id}#/$defs/Asset` });
const POSES = sample.poses.map((pose) => pose.id);
const LATTICE = 48;

const refusal = (run: () => unknown): BodyShapeError => {
  try {
    run();
  } catch (error) {
    if (error instanceof BodyShapeError) return error;
    throw error;
  }
  throw new Error("evaluate did not throw BodyShapeError");
};

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "hand-vectors": {
      subject: () => ({
        projection: vectors.cases.map((c) => {
          const found = measured(patched, c.pose);
          for (const [id, views] of Object.entries(c.extents)) for (const view of VIEWS) expectExtent(`${id} ${view}`, found[id]![view], views[view], vectors.toleranceM);
          for (const [id, views] of Object.entries(c.areas)) for (const [view, area] of Object.entries(views)) within(`${id} ${view} area`, Math.abs(found[id]![view as View].area - area), vectors.areaToleranceM2);
          for (const [id, views] of Object.entries(c.rings)) for (const [view, rings] of Object.entries(views)) assert.equal(found[id]![view as View].rings, rings, `${id} ${view} rings`);
          return {
            pose: c.pose,
            extents: Object.fromEntries(Object.keys(c.extents).map((id) => [id, Object.fromEntries(VIEWS.map((view) => [view, edges(found[id]![view])]))])),
            areas: Object.fromEntries(Object.entries(c.areas).map(([id, views]) => [id, Object.fromEntries(Object.keys(views).map((view) => [view, round(found[id]![view as View].area)]))])),
            rings: Object.fromEntries(Object.entries(c.rings).map(([id, views]) => [id, Object.fromEntries(Object.keys(views).map((view) => [view, found[id]![view as View].rings]))])),
          };
        }),
      }),
    },
    "bent-twig": {
      subject: () => {
        const { radius, segments, at } = vectors.twig;
        const solid = { id: "twig", kind: "loft", node: "n", material: "m", sections: at.map((point) => ({ at: point, rx: radius, ry: radius })), capStart: true, capEnd: true, segments };
        const { positions } = tessellateSolid(solid as never, { chordM: 0.001, minSegments: 12, maxSegments: 12 });
        const points = new Set(Array.from({ length: positions.length / 3 }, (_, v) => [0, 1, 2].map((axis) => Math.round(positions[3 * v + axis]! * 1e6) + 0).join(" ")));
        return { projection: [...points].sort() };
      },
    },
    "shapely-union": {
      subject: () => ({
        projection: vectors.cases.map((c) => {
          const found = measured(patched, c.pose);
          return { pose: c.pose, shapes: Object.fromEntries(rigid.map((id) => [id, Object.fromEntries(VIEWS.map((view) => [view, { extent: edges(found[id]![view]), area: round(found[id]![view].area) }]))])) };
        }),
      }),
    },
    "guard-lattice": {
      subject: () => ({
        projection: POSES.map((pose) => {
          const state = evaluate(patched, { kind: "pose", pose }, selector);
          return {
            pose,
            shapes: Object.fromEntries(Object.entries(vectors.shapes).map(([id, of]) => [id, Object.fromEntries(VIEWS.map((view) => {
              const { rings } = state.shapes[view].find((evaluated) => evaluated.shape.id === id)!;
              const guard = guardBody(patched, pose, of, view);
              expectExtent(`${pose} ${id} ${view}`, extentOf(rings.flat(), 0, 0), guard.extent, 1e-9);
              let apart = 0;
              for (let i = 0; i < LATTICE; i++)
                for (let j = 0; j < LATTICE; j++) {
                  const [x, y] = [guard.extent.minX + ((i + 0.37) / LATTICE) * (guard.extent.maxX - guard.extent.minX), guard.extent.minY + ((j + 0.61) / LATTICE) * (guard.extent.maxY - guard.extent.minY)];
                  if (painted(rings, x, y) !== guard.holds(x, y)) apart++;
                }
              return [view, { boxEqual: true, latticeApart: apart }];
            }))])),
          };
        }),
      }),
    },
    "one-body": {
      subject: () => ({
        projection: POSES.map((pose) => {
          const found = measured(patched, pose, false);
          return {
            pose,
            shapes: Object.fromEntries(Object.keys(vectors.shapes).map((id) => {
              const { elevation, front, plan } = found[id]!;
              return [id, {
                height: Math.abs(elevation.minY - front.minY) + Math.abs(elevation.maxY - front.maxY) <= 1e-9,
                forward: Math.abs(elevation.minX - plan.minX) + Math.abs(elevation.maxX - plan.maxX) <= 1e-9,
                lateral: Math.abs(front.minX - plan.minY) + Math.abs(front.maxX - plan.maxY) <= 1e-9,
              }];
            })),
          };
        }),
      }),
    },
    "skin-blend": {
      subject: () => {
        const [stand, stride] = [measured(patched, "stand", false), measured(patched, "passing-left-stance", false)];
        within("skinned box area", Math.abs(stand.soft!.elevation.area - 0.01), 1e-9);
        return { projection: { area: round(stand.soft!.elevation.area), movedWithShank: Math.abs(stride.soft!.elevation.minX - stand.soft!.elevation.minX) + Math.abs(stride.soft!.elevation.minY - stand.soft!.elevation.minY) > 1e-3 } };
      },
    },
    "nearest-depth": {
      subject: () => ({
        projection: vectors.cases.map((c) => {
          const state = evaluate(patched, { kind: "pose", pose: c.pose }, selector);
          const origin = state.bones.pelvis!.origin;
          return {
            pose: c.pose,
            depth: Object.fromEntries(Object.entries(c.depth).map(([id, depth]) => {
              const shape = state.shapes.front.find((evaluated) => evaluated.shape.id === id)!.shape;
              const own = { front: shapeDepth(state, shape, "front") - origin.x, plan: shapeDepth(state, shape, "plan") - origin.y };
              within(`${id} front`, Math.abs(own.front - depth.front), vectors.toleranceM);
              within(`${id} plan`, Math.abs(own.plan - depth.plan), vectors.toleranceM);
              return [id, { front: round(own.front), plan: round(own.plan) }];
            })),
          };
        }),
      }),
    },
    "rest-depth": {
      subject: () => {
        const state = evaluate(patched, { kind: "pose", pose: "stand" }, selector);
        const moved = { elevation: -state.root.z, front: state.root.x, plan: state.root.y };
        return { projection: state.shapes.front.map(({ shape }) => ({ shape: shape.id, views: Object.fromEntries(VIEWS.map((view) => [view, Math.abs(shapeDepth(state, shape, view) - restShapeDepth(patched, shape, view, state.representation) - moved[view]) <= 5e-10])) })) };
      },
    },
    "outline-built-once": {
      subject: () => {
        const ringsOf = (pose: string) => evaluate(patched, { kind: "pose", pose }, selector).shapes.elevation.find((evaluated) => evaluated.shape.id === "grown")!.rings;
        const first = ringsOf("stand");
        const again = ringsOf("stand") === first;
        const turned = ringsOf("stride-left-forward");
        return { projection: { sameOutlineForSamePose: again, anotherPoseBuildsItsOwn: turned !== first, backToFirstBuildsAnew: ringsOf("stand") !== turned } };
      },
    },
    "scale-copies": {
      subject: () => {
        const coarse = { ...authored, denominator: 200, geometry: { elevation: bodies, front: bodies, plan: bodies } } as unknown as AuthoredRepresentation;
        const fine = { ...authored, denominator: 100, geometry: { elevation: bodies, front: bodies, plan: bodies } } as unknown as AuthoredRepresentation;
        const thinner = vectors.solids.map((solid) => (solid.kind === "box" ? { ...solid, size: [solid.size[0], solid.size[1] * 0.5, solid.size[2]] as const } : solid)) as VolumeSolid[];
        return { projection: { sameSolids: compareRepresentations(coarse, fine, () => vectors.solids).kind, differentSolids: compareRepresentations(coarse, fine, (denominator) => (denominator === 200 ? thinner : vectors.solids)).kind } };
      },
    },
    "vectors-accepted": {
      subject: () => {
        const findings = validateAsset(patched).filter((issue) => issue.code.startsWith("body-") || issue.code === "shape-field" || issue.code === "evaluation-failed").map((issue) => issue.code);
        assert.equal(conforms(patched), true, JSON.stringify(conforms.errors?.slice(0, 3)));
        assert.deepEqual(findings, []);
        return { projection: { schemaValid: conforms(patched) as boolean, findings } };
      },
    },
    "refused-bodies": {
      subject: () => ({
        projection: vectors.refused.map((c) => {
          const asset = withShapes([body("flat", c.geometry)]);
          const issues = validateAsset(asset).filter((issue) => issue.code === c.code);
          assert.ok(issues.length > 0, `${c.name}: no ${c.code}`);
          for (const issue of issues) assert.ok(issue.path.includes(".geometry.") && issue.message.en.length > 0 && issue.message.de.length > 0, `${c.name}: ${c.code} lacks a path or a bilingual message`);
          assert.equal(conforms(asset), c.schema, `${c.name}: ajv verdict`);
          return { name: c.name, code: c.code, schemaValid: conforms(asset) as boolean };
        }),
      }),
    },
    "named-refusals": {
      subject: () => {
        const unknown = refusal(() => evaluate(withShapes([body("flat", { of: ["plate", "no-such-solid"] })]), { kind: "pose", pose: "stand" }, selector));
        const shape = { ...body("flat", { of: ["plate"] }), bone: sample.rig.root } as Shape;
        const asset = { ...patched, symbols: [{ ...sample.symbols[0]!, id: "body-symbol", geometry: { elevation: [shape], front: [shape], plan: [shape] } }] } as unknown as Asset;
        const inSymbol = refusal(() => evaluate(asset, { kind: "pose", pose: "stand" }, { kind: "symbol", symbol: "body-symbol" }));
        return {
          projection: {
            unknownSolid: { names: [unknown.asset, unknown.shape, unknown.solid], english: unknown.reason.en.includes("no-such-solid"), german: unknown.reason.de.includes("no-such-solid") },
            symbol: { names: [inSymbol.asset, inSymbol.shape, inSymbol.solid], english: inSymbol.reason.en.includes("flat"), german: inSymbol.reason.de.includes("flat"), validator: validateAsset(asset).some((issue) => issue.code === "body-in-symbol") },
          },
        };
      },
    },
  },
});
