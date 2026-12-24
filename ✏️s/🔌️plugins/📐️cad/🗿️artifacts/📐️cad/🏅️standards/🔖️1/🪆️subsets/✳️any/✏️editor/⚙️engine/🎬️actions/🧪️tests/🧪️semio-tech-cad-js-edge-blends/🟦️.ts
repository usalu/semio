/** 🧷️ The TypeScript fillet and chamfer analysis against the kernel table and the shared session fixture, with `three` as the third-party reference. */
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import * as THREE from "three";
import { Model } from "@semio-tech/s-spatial-kernel-ts/geometry/model";
import { preciseSpatialKernelMath } from "@semio-tech/s-spatial-kernel-ts/preview";
import { applyModelDiff, type SpatialKernel } from "@semio-tech/s-spatial-kernel-ts/spatial";
import { parseInteractionSpec } from "@semio-tech/s-spatial-kernel-ts/geometry/interaction-spec";
import { analyseBlend, blendOutline, solidEdges, type BlendShape, type PlanarSolid } from "../../🎰️interaction-state/🎨️edge-blend/🟦️.ts";
import { BLEND_REFUSALS } from "../../🎰️interaction-state/🎨️edge-blend/🗣️refusals/🟦️.ts";
import { attachSceneIndex, boxElement, buildSceneIndex, prismSolid, type SceneElement } from "../../🎰️interaction-state/🧲️scene-index/🟦️.ts";
import { applyEffectAsync } from "../../🎰️interaction-state/🟦️.ts";
import { ownedSolid } from "../../🎰️interaction-state/🎨️edge-blend/🧊️scene-solids/🟦️.ts";
import { formatQuantity } from "../../🖼️display-model/🟦️.ts";
import { readoutLines } from "../../../📺️renderer/🖼️display/📊️readout/🟦️.tsx";
import { blend } from "../../../🗿️artifact/🏃️interaction-runtime/🎨️blend/🟦️.ts";
import { resolveCommitParams } from "../../../🗿️artifact/🏃️interaction-runtime/🎚️commit-params/🟦️.ts";
import { measuredTargets } from "../../../🗿️artifact/🏃️interaction-runtime/📏️selection-records/🟦️.ts";
import { applyObjectChanges } from "../../../🗿️artifact/📨️interaction-model/🟦️.ts";
import type { ActionsTestDependencies } from "../../🎒️test-dependencies/🟦️.ts";
import type { Vec3 } from "@semio-tech/framework/3d";

const ROOT = "../../../../../../../../../../../../../../";
const KERNEL_TABLE = `${ROOT}🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/🎨️blend/🧪️tests/🧫️fixtures/🎨️solid-edges/🔣️.json`;
const SESSION_TABLE = "../../../../../../../../../🎬️interaction-spec/🧪️tests/🧫️fixtures/🎨️edge-blends/🔣️.json";

type Row = Record<string, any>;

export function prism(outline: number[][], height: number, holes: number[][][] = []): PlanarSolid {
  const rings: number[][][] = [outline, ...holes];
  let next = 0;
  const index = rings.map((ring) => ring.map(() => next++));
  const bottom = rings.flat().map(([x, y]): Vec3 => [x!, y!, 0]);
  const points = [...bottom, ...bottom.map(([x, y]): Vec3 => [x, y, height])];
  const sides = index.flatMap((ring) => ring.map((a, i) => ({ loops: [[a, ring[(i + 1) % ring.length]!, ring[(i + 1) % ring.length]! + next, a + next]] })));
  return { points, faces: [{ loops: index.map((ring) => ring.map((i) => i + next)) }, { loops: index.map((ring) => [...ring].reverse()) }, ...sides] };
}

export const solidOf = (row: Row): PlanarSolid => (row.kind === "prism" ? prism(row.outline, row.height, row.holes) : { points: row.points, faces: (row.faces as number[][][]).map((loops) => ({ loops })) });

const midpoint = (solid: PlanarSolid, [a, b]: readonly [number, number]): THREE.Vector3 => new THREE.Vector3(...solid.points[a]!).lerp(new THREE.Vector3(...solid.points[b]!), 0.5);

function edgeAt(solid: PlanarSolid, point: Vec3): number {
  const gaps = solidEdges(solid).map((edge) => midpoint(solid, edge).distanceTo(new THREE.Vector3(...point)));
  return gaps.indexOf(Math.min(...gaps));
}

function faceAt(solid: PlanarSolid, point: Vec3): number {
  const at = new THREE.Vector3(...point);
  const found = solid.faces.findIndex((face) => {
    const corners = face.loops[0]!.map((i) => new THREE.Vector3(...solid.points[i]!));
    const plane = new THREE.Plane().setFromCoplanarPoints(corners[0]!, corners[1]!, corners[2]!);
    return Math.abs(plane.distanceToPoint(at)) < 1e-6 && new THREE.Box3().setFromPoints(corners).expandByScalar(1e-6).containsPoint(at);
  });
  if (found < 0) throw new Error(`no face holds ${point.join(" ")}`);
  return found;
}

/** 🕸️ A planar solid as model topology under one object, the way an exact kernel body reaches the model. */
export function solidModel(object: string, solid: PlanarSolid, model: Model = new Model()): Model {
  const edges = solidEdges(solid);
  const edgeOf = (a: number, b: number): string => `${object}-e${edges.findIndex(([x, y]) => (x === a && y === b) || (x === b && y === a))}`;
  const wires = solid.faces.flatMap((face, f) => face.loops.map((loop, l) => ({ id: `${object}-w${f}-${l}`, edgeIds: loop.map((a, i) => edgeOf(a, loop[(i + 1) % loop.length]!)) })));
  applyModelDiff(model, {
    vertices: { added: solid.points.map((position, i) => ({ id: `${object}-v${i}`, position })) },
    edges: { added: edges.map(([a, b], i) => ({ id: `${object}-e${i}`, vertexIds: [`${object}-v${a}`, `${object}-v${b}`] })) },
    wires: { added: wires },
    faces: { added: solid.faces.map((face, f) => ({ id: `${object}-f${f}`, wireIds: face.loops.map((_, l) => `${object}-w${f}-${l}`) })) },
    shells: { added: [{ id: `${object}-shell`, faceIds: solid.faces.map((_, f) => `${object}-f${f}`) }] },
    solids: { added: [{ id: `${object}-solid`, shellIds: [`${object}-shell`] }] },
  } as unknown as Parameters<typeof applyModelDiff>[1]);
  applyObjectChanges(model, [{ id: object, before: null, after: { id: object, typology: "spatial.shape.solid.derived", primitives: { solid: `${object}-solid` }, attributes: {} } as never }], "after");
  return model;
}

function sessionScene(objects: readonly Row[]): { readonly model: Model; readonly solids: ReadonlyMap<string, PlanarSolid | null> } {
  const derived = objects.find((object) => object.solid);
  if (derived) {
    const solid = solidOf(derived.solid);
    return { model: solidModel(derived.id, solid), solids: new Map([[derived.id as string, solid]]) };
  }
  const elements = objects.map((o): SceneElement => (o.points ? { id: o.id, typology: o.typology, points: o.points } : boxElement(o.id, o.typology, o.origin, o.extent, o.yaw)));
  const model = new Model();
  attachSceneIndex(model, buildSceneIndex(elements, null));
  return { model, solids: new Map(elements.map((element) => [element.id, prismSolid(element)])) };
}

/** 🎯️ The selection target of a fixture pick: the edge or face of the object's solid at `at`. */
export function pickedTarget(model: Model, pick: Row): { readonly kind: "edge" | "face" | "object"; readonly id: string } {
  if (pick.kind === "object") return { kind: "object", id: pick.object };
  const found = ownedSolid(model, pick.object);
  if (!found || typeof found === "string") return { kind: "edge", id: `${pick.object}.edge.0` };
  const number = pick.kind === "edge" ? edgeAt(found.solid, pick.at) : faceAt(found.solid, pick.at);
  return { kind: pick.kind, id: `${pick.object}.${pick.kind as "edge" | "face"}.${number}` };
}

export async function registerEdgeBlendTests(vitest: NonNullable<ImportMeta["vitest"]>, dependencies: ActionsTestDependencies): Promise<void> {
  const { resolveDisplay } = dependencies;
  const M = preciseSpatialKernelMath;
  const { describe, expect, it } = vitest;
  const read = (path: string): Row => JSON.parse(readFileSync(fileURLToPath(new URL(path, import.meta.url)), "utf8"));
  const close = (actual: unknown, expected: unknown, path: string): void => {
    if (typeof expected === "number") expect(Math.abs((actual as number) - expected), `${path}: ${String(actual)} vs ${expected}`).toBeLessThanOrEqual(1e-6);
    else if (Array.isArray(expected)) expected.forEach((member, i) => close((actual as unknown[])?.[i], member, `${path}[${i}]`));
    else if (expected && typeof expected === "object") for (const [key, member] of Object.entries(expected)) close((actual as Row)?.[key], member, `${path}.${key}`);
    else expect(actual, path).toBe(expected);
  };
  const sameLine = (a: readonly Vec3[], b: readonly Vec3[]): boolean => [a, [...a].reverse()].some((line) => line.length === b.length && line.every((point, i) => new THREE.Vector3(...point).distanceTo(new THREE.Vector3(...b[i]!)) <= 1e-6));

  describe("edge blends: kernel table", () => {
    const cases = (read(KERNEL_TABLE).cases as Row[]).filter((row) => row.solid.kind === "prism" || row.solid.kind === "polyhedron");
    for (const row of cases) {
      it(row.name, () => {
        const solid = solidOf(row.solid);
        const picked = (row.edges as Vec3[]).map((point) => edgeAt(solid, point));
        const found = analyseBlend(solid, picked, row.blend as BlendShape);
        if (row.expect.refused && row.expect.refused !== "radius-too-large") {
          expect(found).toEqual({ refused: row.expect.refused });
          return;
        }
        if ("refused" in found) throw new Error(found.refused);
        close(found.largest, row.expect.limit, "limit");
        expect(found.largest < row.size).toBe(row.expect.refused === "radius-too-large");
        expect(found.lines.length).toBe(4 * found.count);
        expect(found.lines[2]!.length).toBe(row.blend === "fillet" ? 9 : 2);
        const outline = blendOutline(found, row.size);
        if (row.blend === "chamfer") {
          const sorted = [...new Set(picked)].sort((x, y) => x - y);
          outline.forEach((border, i) => {
            if (i % 4 >= 2) return;
            const [from, to] = solidEdges(solid)[sorted[Math.floor(i / 4)]!]!.map((point) => new THREE.Vector3(...solid.points[point]!));
            const middle = new THREE.Vector3(...border[0]!).lerp(new THREE.Vector3(...border[1]!), 0.5);
            close(new THREE.Line3(from, to).closestPointToPoint(middle, false, new THREE.Vector3()).distanceTo(middle), row.size, "setback");
          });
        }
      });
    }
  });

  describe("edge blends: session fixture", () => {
    const fixture = read(SESSION_TABLE);
    for (const row of fixture.cases as Row[]) {
      it(row.name, async () => {
        const { model } = sessionScene(fixture.scenes[row.scene].objects);
        const targets = (row.picks as Row[]).map((pick) => pickedTarget(model, pick));
        const context: Row = { picks: targets };
        const selection = { kind: "path", root: "context", segments: [{ kind: "field", name: "picks" }] };
        await applyEffectAsync(
          { mutation: "scene.edgeBlend", selection, shape: row.shape, assignTo: { root: "context", segments: [{ kind: "field", name: "blend" }] } } as never,
          context,
          { kind: "confirm" },
          {} as SpatialKernel,
          model,
          undefined,
          M,
        );
        const spec = parseInteractionSpec({
          schema: "spatial.interaction",
          id: "test.blend",
          version: "1",
          machine: { initial: "s", states: [{ name: "s" }] },
          display: { states: [{ state: "s", items: [{ kind: "blend-outline", id: "o", role: "preview", selection, shape: row.shape, size: { kind: "const", value: row.size } }] }] },
          commit: { operation: { kind: "action", action: "command.finish" } },
        })!;
        expect(spec).not.toBeNull();
        const items = resolveDisplay(spec, "s", context, M, model).items;
        if (row.expect === null) {
          expect(context.blend).toBeNull();
          expect(items).toEqual([]);
          return;
        }
        if (row.expect.refused) {
          expect(context.blend.refused).toBe(row.expect.refused);
          expect(context.blend.reason).toEqual(BLEND_REFUSALS[row.expect.refused as keyof typeof BLEND_REFUSALS]);
          expect(items).toEqual([]);
          return;
        }
        const { lines, ...measures } = row.expect;
        expect(context.blend.refused).toBeUndefined();
        close(context.blend, measures, "blend");
        expect(context.blend.edges).toEqual(targets.map((target) => target.id));
        if (lines.length === 0) {
          expect(items).toEqual([]);
          return;
        }
        const drawn = items[0]!.params!.lines as Vec3[][];
        const borders = drawn.filter((_, i) => i % 4 < 2);
        expect(borders.length).toBe(lines.length);
        for (const line of lines as Vec3[][]) expect(borders.some((border) => sameLine(border, line)), JSON.stringify(line)).toBe(true);
      });
    }
  });

  describe("edge blends: session behaviour", () => {
    it("builds no solid blend without a kernel for it and says why", async () => {
      const scene = box();
      await expect(blend("edit.fillet", { edges: ["block.edge.0"], radius: 0.5 }, scene.model, {} as SpatialKernel)).rejects.toThrow("This kernel cannot build");
      await expect(blend("edit.fillet", { edges: ["block.edge.0"], radius: 5 }, scene.model, {} as SpatialKernel)).rejects.toThrow("the size must be at most 1.999");
      await expect(blend("edit.chamfer", { edges: ["block.edge.99"], distance: 0.5 }, scene.model, {} as SpatialKernel)).rejects.toThrow(BLEND_REFUSALS["edge-gone"].en);
    });

    const box = () => sessionScene([{ id: "block", typology: "spatial.shape.primitive.box", origin: [0, 0, 0], extent: [4, 3, 2], yaw: 0 }]);

    it("answers a thousand random picks on a box quickly", () => {
      const solid = box().solids.get("block")!;
      let seed = 7;
      const random = (below: number): number => (seed = (seed * 48271) % 2147483647) % below;
      const before = performance.now();
      for (let i = 0; i < 1000; i++) analyseBlend(solid, Array.from({ length: 1 + random(12) }, () => random(12)), i % 2 === 0 ? "fillet" : "chamfer");
      expect(performance.now() - before).toBeLessThan(2000);
    });

    it("names the owner and length of picked components", async () => {
      const scene = box();
      const [edge] = await measuredTargets(scene.model, [{ kind: "edge", id: "block.edge.0" } as never], {} as SpatialKernel);
      expect(edge).toMatchObject({ owner: "block", ownerKind: "solid", length: 4 });
      const solid = prism([[0, 0], [2, 0], [2, 2], [0, 2]], 1);
      const [face, corner] = await measuredTargets(solidModel("body", solid), [{ kind: "face", id: "body-f0" }, { kind: "vertex", id: "body-v0" }] as never, {} as SpatialKernel);
      expect(face).toMatchObject({ owner: "body", ownerKind: "solid" });
      expect(corner).toMatchObject({ owner: "body", ownerKind: "solid" });
    });

    it("admits the blend commits by their exact parameter names", () => {
      expect(resolveCommitParams("edit.fillet", { edges: ["a"], radius: 1 }).refused).toEqual([]);
      expect(resolveCommitParams("edit.chamfer", { edges: [{ id: "a" }], distance: 1 }).refused).toEqual([]);
      expect(resolveCommitParams("edit.fillet", { edges: [], radius: 0 }).refused).toEqual(["edges", "radius"]);
      expect(resolveCommitParams("edit.chamfer", { edges: ["a"], radius: 1 }).refused).toEqual(["radius", "distance"]);
    });

    it("shows a localized plain value in the reader's language", () => {
      const value = { en: "outward", de: "außen" };
      expect([formatQuantity(value, "plain", "en"), formatQuantity(value, "plain", "de")]).toEqual(["outward", "außen"]);
      const spec = parseInteractionSpec({
        schema: "spatial.interaction",
        id: "test.plain",
        version: "1",
        machine: { initial: "s", states: [{ name: "s" }] },
        display: { states: [{ state: "s", items: [{ kind: "readout", id: "r", rows: [{ id: "way", label: { native: { en: "Way", de: "Art" }, reuse: { en: "Way", de: "Art" } }, value: { kind: "const", value }, quantity: "plain" }] }] }] },
        commit: { operation: { kind: "action", action: "command.finish" } },
      })!;
      const display = resolveDisplay(spec, "s", {}, M);
      expect(readoutLines(display, "native", "de")[0]!.text).toBe("außen");
      expect(readoutLines(display, "native", "en")[0]!.text).toBe("outward");
    });
  });
}
