/** 🌿️ The `body` shape: named body solids of the volume of its scale, carried by the frames that pose them and drawn as the union of what they cast in the side elevation, the front elevation and the plan.
 *
 * THE REFERENCES are shapely with numpy (🐍️.py: the union of the projected triangles of the kernel meshes, placed by the hand-written basis), the posed solids of the silhouette guard themselves (their box and a lattice of points against their triangles) and ajv; the numbers of the vectors are hand-computed.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🧊️body-shape/🔣️.json — the vectors
 */
import Ajv from "ajv";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import type { Asset, AuthoredRepresentation, AuthoredVolume, Shape, VolumeSolid } from "../../🧬️schema/🟦️.ts";
import { validateAsset } from "../../🔨️modules/🗂️catalog/🟦️.ts";
import { project, worldSolids } from "../../🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
import { compareRepresentations } from "../../🔨️modules/🖨️representation/🟦️.ts";
import { copyMesh, repeatMaps } from "../../🔨️modules/🧊️volume/🥽️posed/🟦️.ts";
import { qualityOf } from "../../🔨️modules/🧊️volume/⏱️job/🟦️.ts";
import { BodyShapeError, evaluate, restShapeDepth, shapeDepth } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { STAFFAGE_ROOT, fixture, requireTool } from "../🧰️support/🧰️.ts";
import { python } from "../🧰️support/🐍️.ts";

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
  refused: { name: string; code: string; schema: boolean; geometry: Record<string, unknown> }[];
};

const VIEWS = ["elevation", "front", "plan"] as const;
const vectors = fixture<Vectors>("🧊️body-shape");
const sample = fixture<{ asset: Asset }>("👤️sample-figure").asset;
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

const expectExtent = (label: string, actual: Extent, expected: Extent, tolerance: number): void => {
  for (const edge of ["minX", "maxX", "minY", "maxY"] as const) expect(Math.abs(actual[edge] - expected[edge]), `${label} ${edge}`).toBeLessThanOrEqual(tolerance);
};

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

describe("🌿️ a body shape in the three views", () => {
  for (const c of vectors.cases)
    it(`is the hand-computed body: ${c.name}`, () => {
      const found = measured(patched, c.pose);
      for (const [id, views] of Object.entries(c.extents)) for (const view of VIEWS) expectExtent(`${id} ${view}`, found[id]![view], views[view], vectors.toleranceM);
      for (const [id, views] of Object.entries(c.areas)) for (const [view, area] of Object.entries(views)) expect(Math.abs(found[id]![view as View].area - area), `${id} ${view} area`).toBeLessThanOrEqual(vectors.areaToleranceM2);
      for (const [id, views] of Object.entries(c.rings)) for (const [view, rings] of Object.entries(views)) expect(found[id]![view as View].rings, `${id} ${view} rings`).toBe(rings);
    });

  it("equals the outlines that shapely unites from the triangles numpy places", { timeout: 300_000 }, () => {
    requireTool("uv");
    const directory = mkdtempSync(join(tmpdir(), "staffage-body-"));
    try {
      const rigid = Object.fromEntries(Object.entries(vectors.shapes).filter(([, of]) => of.every((id) => vectors.solids.find((solid) => solid.id === id)!.weights === undefined)));
      const meshes = Object.fromEntries(vectors.solids.map((solid) => {
        const mesh = copyMesh(solid, qualityOf(sample));
        const maps = solid.repeat === undefined ? [{ a: [1, 0, 0, 0, 1, 0, 0, 0, 1], b: [0, 0, 0] }] : repeatMaps(solid.repeat);
        const copies = maps.map(({ a, b }) => ({ indices: [...mesh.indices], positions: Array.from({ length: mesh.positions.length }, (_, i) => a[3 * (i % 3)]! * mesh.positions[i - (i % 3)]! + a[3 * (i % 3) + 1]! * mesh.positions[i - (i % 3) + 1]! + a[3 * (i % 3) + 2]! * mesh.positions[i - (i % 3) + 2]! + b[i % 3]!) }));
        return [solid.id, { copies }];
      }));
      const input = join(directory, "input.json");
      writeFileSync(input, JSON.stringify({ meshes, shapes: rigid, cases: vectors.cases }));
      const reference = JSON.parse(python(join(STAFFAGE_ROOT, "🧪️tests/🧊️body-shape/🐍️.py"), "geometry", [input])) as Record<string, Record<string, Record<View, Extent & { area: number }>>>;
      for (const c of vectors.cases) {
        const found = measured(patched, c.pose);
        for (const id of Object.keys(rigid))
          for (const view of VIEWS) {
            expectExtent(`${c.pose} ${id} ${view} (shapely)`, found[id]![view], reference[c.pose]![id]![view], vectors.toleranceM);
            expect(Math.abs(found[id]![view].area - reference[c.pose]![id]![view].area), `${c.pose} ${id} ${view} area`).toBeLessThanOrEqual(vectors.areaToleranceM2);
          }
      }
    } finally {
      rmSync(directory, { recursive: true, force: true });
    }
  });

  it("is the body the silhouette guard reads in every pose: the box of the posed triangles of its solids, and on a lattice of 48 by 48 points inside exactly where a triangle is, repeated and skinned solids too", () => {
    const LATTICE = 48;
    for (const pose of sample.poses) {
      const state = evaluate(patched, { kind: "pose", pose: pose.id }, selector);
      for (const [id, of] of Object.entries(vectors.shapes))
        for (const view of VIEWS) {
          const { rings } = state.shapes[view].find((evaluated) => evaluated.shape.id === id)!;
          const guard = guardBody(patched, pose.id, of, view);
          expectExtent(`${pose.id} ${id} ${view}`, extentOf(rings.flat(), 0, 0), guard.extent, 1e-9);
          let apart = 0;
          for (let i = 0; i < LATTICE; i++)
            for (let j = 0; j < LATTICE; j++) {
              const [x, y] = [guard.extent.minX + ((i + 0.37) / LATTICE) * (guard.extent.maxX - guard.extent.minX), guard.extent.minY + ((j + 0.61) / LATTICE) * (guard.extent.maxY - guard.extent.minY)];
              if (painted(rings, x, y) !== guard.holds(x, y)) apart++;
            }
          expect(apart, `${pose.id} ${id} ${view} lattice points`).toBe(0);
        }
    }
  });

  it("is one body in the three views at every pose", () => {
    for (const pose of sample.poses) {
      const found = measured(patched, pose.id, false);
      for (const id of Object.keys(vectors.shapes)) {
        const { elevation, front, plan } = found[id]!;
        expect(Math.abs(elevation.minY - front.minY) + Math.abs(elevation.maxY - front.maxY), `${pose.id} ${id} height`).toBeLessThanOrEqual(1e-9);
        expect(Math.abs(elevation.minX - plan.minX) + Math.abs(elevation.maxX - plan.maxX), `${pose.id} ${id} forward`).toBeLessThanOrEqual(1e-9);
        expect(Math.abs(front.minX - plan.minY) + Math.abs(front.maxX - plan.maxY), `${pose.id} ${id} lateral`).toBeLessThanOrEqual(1e-9);
      }
    }
  });

  it("follows the blend of the skin weights: the skinned box moves when the shank swings and the thigh does not", () => {
    const [stand, stride] = [measured(patched, "stand", false), measured(patched, "passing-left-stance", false)];
    expect(Math.abs(stand.soft!.elevation.area - 0.01)).toBeLessThanOrEqual(1e-9);
    expect(Math.abs(stride.soft!.elevation.minX - stand.soft!.elevation.minX) + Math.abs(stride.soft!.elevation.minY - stand.soft!.elevation.minY)).toBeGreaterThan(1e-3);
  });

  for (const c of vectors.cases)
    it(`ranks the shape by its nearest vertex: ${c.name}`, () => {
      const state = evaluate(patched, { kind: "pose", pose: c.pose }, selector);
      const origin = state.bones.pelvis!.origin;
      for (const [id, depth] of Object.entries(c.depth)) {
        const shape = state.shapes.front.find((evaluated) => evaluated.shape.id === id)!.shape;
        expect(Math.abs(shapeDepth(state, shape, "front") - origin.x - depth.front), `${id} front`).toBeLessThanOrEqual(vectors.toleranceM);
        expect(Math.abs(shapeDepth(state, shape, "plan") - origin.y - depth.plan), `${id} plan`).toBeLessThanOrEqual(vectors.toleranceM);
      }
    });

  it("ranks the shape at rest by the rest frames: the pose that only moves the root ranks it that much nearer", () => {
    const state = evaluate(patched, { kind: "pose", pose: "stand" }, selector);
    const moved = { elevation: -state.root.z, front: state.root.x, plan: state.root.y };
    for (const { shape } of state.shapes.front) for (const view of VIEWS) expect(shapeDepth(state, shape, view) - restShapeDepth(patched, shape, view, state.representation), `${shape.id} ${view}`).toBeCloseTo(moved[view], 9);
  });

  it("builds the outline of a pose once and the outline of another pose anew", () => {
    const ringsOf = (pose: string) => evaluate(patched, { kind: "pose", pose }, selector).shapes.elevation.find((evaluated) => evaluated.shape.id === "grown")!.rings;
    const first = ringsOf("stand");
    expect(ringsOf("stand")).toBe(first);
    const turned = ringsOf("stride-left-forward");
    expect(turned).not.toBe(first);
    expect(ringsOf("stand")).not.toBe(turned);
  });

  it("is a copy of another scale only where the solids it names are the same geometry", () => {
    const coarse = { ...authored, denominator: 200, geometry: { elevation: bodies, front: bodies, plan: bodies } } as unknown as AuthoredRepresentation;
    const fine = { ...authored, denominator: 100, geometry: { elevation: bodies, front: bodies, plan: bodies } } as unknown as AuthoredRepresentation;
    const thinner = vectors.solids.map((solid) => (solid.kind === "box" ? { ...solid, size: [solid.size[0], solid.size[1] * 0.5, solid.size[2]] as const } : solid)) as VolumeSolid[];
    expect(compareRepresentations(coarse, fine, () => vectors.solids).kind).toBe("identical");
    expect(compareRepresentations(coarse, fine, (denominator) => (denominator === 200 ? thinner : vectors.solids)).kind).toBe("distinct");
  });
});

describe("🌿️ a body shape that cannot be drawn from the body is refused", () => {
  const schema = JSON.parse(readFileSync(new URL("../../🧬️schema/🔣️.json", import.meta.url), "utf8"));
  const ajv = new Ajv({ strict: true, allErrors: true });
  ajv.addSchema(schema);
  const conforms = ajv.compile({ $ref: `${schema.$id}#/$defs/Asset` });

  it("accepts the shapes of the vectors in the schema and in the validator", () => {
    expect(conforms(patched), JSON.stringify(conforms.errors?.slice(0, 3))).toBe(true);
    expect(validateAsset(patched).filter((issue) => issue.code.startsWith("body-") || issue.code === "shape-field" || issue.code === "evaluation-failed")).toEqual([]);
  });

  for (const c of vectors.refused) {
    const asset = withShapes([body("flat", c.geometry)]);

    it(`${c.name}: the validator reports ${c.code} at the shape in both languages`, () => {
      const issues = validateAsset(asset).filter((issue) => issue.code === c.code);
      expect(issues.length).toBeGreaterThan(0);
      for (const issue of issues) {
        expect(issue.path).toContain(".geometry.");
        expect(issue.message.en.length).toBeGreaterThan(0);
        expect(issue.message.de.length).toBeGreaterThan(0);
      }
    });

    it(`${c.name}: ajv ${c.schema ? "accepts what only the validator can judge" : "rejects the document"}`, () => {
      expect(conforms(asset)).toBe(c.schema);
    });
  }

  it("is not drawn from a solid the body does not have: evaluate throws a named error in both languages", () => {
    const asset = withShapes([body("flat", { of: ["plate", "no-such-solid"] })]);
    const run = (): unknown => evaluate(asset, { kind: "pose", pose: "stand" }, selector);
    expect(run).toThrow(BodyShapeError);
    try {
      run();
    } catch (error) {
      const refusal = error as BodyShapeError;
      expect([refusal.asset, refusal.shape, refusal.solid]).toEqual([sample.id, "flat", "no-such-solid"]);
      expect(refusal.reason.en).toContain("no-such-solid");
      expect(refusal.reason.de).toContain("no-such-solid");
    }
  });

  it("has no drawing in a symbol: evaluate throws a named error and the validator reports body-in-symbol", () => {
    const shape = { ...body("flat", { of: ["plate"] }), bone: sample.rig.root } as Shape;
    const asset = { ...patched, symbols: [{ ...sample.symbols[0]!, id: "body-symbol", geometry: { elevation: [shape], front: [shape], plan: [shape] } }] } as unknown as Asset;
    const run = (): unknown => evaluate(asset, { kind: "pose", pose: "stand" }, { kind: "symbol", symbol: "body-symbol" });
    expect(run).toThrow(BodyShapeError);
    try {
      run();
    } catch (error) {
      const refusal = error as BodyShapeError;
      expect([refusal.asset, refusal.shape, refusal.solid]).toEqual([sample.id, "flat", null]);
      expect(refusal.reason.en).toContain("flat");
      expect(refusal.reason.de).toContain("flat");
    }
    expect(validateAsset(asset).some((issue) => issue.code === "body-in-symbol")).toBe(true);
  });
});
