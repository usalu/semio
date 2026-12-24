/** 🧪️ The TypeScript implementation of the shared interaction vocabulary, case by case against the language-neutral fixtures, with `three` as the third-party reference. */
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import * as THREE from "three";
import { UNBUILT_ACTIONS } from "../../🏃️action-execution/🟦️.ts";
import { NURBSCurve } from "three/examples/jsm/curves/NURBSCurve.js";
import { ConvexHull } from "three/examples/jsm/math/ConvexHull.js";
import { evalExpr, isExpr, type Expr, type ExprEnv } from "@semio-tech/s-spatial-kernel-ts/geometry/expressions";
import { brokenDefinitionNames, brokenKeyStates, commitRepeats, interactionDefinitions, parseInteractionSpec, alongAxis, pointerAxisRevision, statePointerAxis, type DisplayItemSpec, type InteractionSpec } from "@semio-tech/s-spatial-kernel-ts/geometry/interaction-spec";
import { parseLocalizedLabel } from "@semio-tech/s-spatial-kernel-ts/geometry/localized-label";
import { Model } from "@semio-tech/s-spatial-kernel-ts/geometry/model";
import { listModelDefinitionManifests, presentedModelDefinitionIds } from "@semio-tech/s-spatial-kernel-ts/geometry/definition-catalog";
import { assertActionAvailableInModelDefinition, listSpatialInteractionsForModelDefinition, loadSpatialInteraction } from "@semio-tech/s-spatial-kernel-ts/geometry/definition-ownership";
import { preciseSpatialKernelMath } from "@semio-tech/s-spatial-kernel-ts/preview";
import { applyModelDiff, type SpatialKernel } from "@semio-tech/s-spatial-kernel-ts/spatial";
import { partGeometry } from "../../../📺️renderer/🖼️display/📐️annotations/🟦️.tsx";
import { readoutLines } from "../../../📺️renderer/🖼️display/📊️readout/🟦️.tsx";
import { resolveCommitParams, transformPoint, CommitRefusal } from "../../../🗿️artifact/🏃️interaction-runtime/🎚️commit-params/🟦️.ts";
import { measuredTargets } from "../../../🗿️artifact/🏃️interaction-runtime/📏️selection-records/🟦️.ts";
import { construct, type ConstructAction } from "../../../🗿️artifact/🏃️interaction-runtime/🏗️construct/🟦️.ts";
import { createInteractionRuntime } from "../../../🗿️artifact/🏃️interaction-runtime/🟦️.ts";
import { applyObjectChanges, DocumentHistory } from "../../../🗿️artifact/📨️interaction-model/🟦️.ts";
import { pickedTarget, solidModel, solidOf } from "../🧪️semio-tech-cad-js-edge-blends/🟦️.ts";
import { boxElement, objectElement, attachSceneIndex, buildSceneIndex, sceneElements, setSceneGrid, solidVertices, type SceneElement } from "../../🎰️interaction-state/🧲️scene-index/🟦️.ts";
import { chainCurves, distinctWires } from "../../🎰️interaction-state/〰️wires/🟦️.ts";
import { applyEffectAsync, offeredEntryRows } from "../../🎰️interaction-state/🟦️.ts";
import { pointerPayload, type Pointer } from "../../🎰️interaction-state/🤏️pointer/🟦️.ts";
import { boxPartCorners, boxPartVolume, roundPartAxis, formatMarker, parseBoxParts, dimensionOffset, formatDisplayText, formatQuantity, triangulateOutline, type BoxPart, type DisplayModel, type DisplayValue } from "../../🖼️display-model/🟦️.ts";
import type { ActionsTestDependencies } from "../../🎒️test-dependencies/🟦️.ts";
import type { Vec3 } from "@semio-tech/framework/3d";

const FIXTURES = "../../../../../../../../../🎬️interaction-spec/🧪️tests/🧫️fixtures/";
const ASSETS = "../../../../../📚️examples/🖼️assets/🏗️modelDefinitions/";

type Row = Record<string, any>;

export async function registerRichnessTests(vitest: NonNullable<ImportMeta["vitest"]>, dependencies: ActionsTestDependencies): Promise<void> {
  const { __actionsTestRuntime, resolveDisplay } = dependencies;
  __actionsTestRuntime!.bootstrapCadModules();
  const M = preciseSpatialKernelMath;
  const { BrepjsKernel } = await import("@semio-tech/cad-js/testing/spatial-kernel/brepjs");
  const { describe, expect, it } = vitest;
  const read = (folder: string): { cases: Row[]; scenes?: Record<string, Row>; tolerance?: number } => JSON.parse(readFileSync(fileURLToPath(new URL(`${FIXTURES}${folder}/🔣️.json`, import.meta.url)), "utf8"));
  const near = (actual: unknown, expected: unknown, path = "$"): void => {
    if (typeof expected === "number") {
      expect(typeof actual, path).toBe("number");
      expect(Math.abs((actual as number) - expected), `${path}: ${actual} vs ${expected}`).toBeLessThanOrEqual(1e-9 * Math.max(1, Math.abs(expected)));
    } else if (Array.isArray(expected)) {
      expect(Array.isArray(actual), path).toBe(true);
      expect((actual as unknown[]).length, path).toBe(expected.length);
      expected.forEach((member, i) => near((actual as unknown[])[i], member, `${path}[${i}]`));
    } else if (expected && typeof expected === "object") {
      for (const [key, member] of Object.entries(expected)) near((actual as Row | null | undefined)?.[key], member, `${path}.${key}`);
    } else if (expected === null) expect(actual ?? null, path).toBeNull();
    else expect(actual, path).toBe(expected);
  };
  const env = (context: Row = {}, rest: Partial<ExprEnv> = {}): ExprEnv => ({ context: structuredClone(context), preview: M, ...rest });
  const elementOf = (o: Row): SceneElement => (o.points ? { id: o.id, typology: o.typology, points: o.points } : objectElement(o as Parameters<typeof objectElement>[0]));
  const corners = (box: Row): THREE.Vector3[] => {
    const matrix = new THREE.Matrix4().makeRotationZ(box.yaw ?? 0).setPosition(box.origin[0], box.origin[1], box.origin[2]);
    const [start, end] = (box.mitre ?? [0, 0]) as [number, number];
    return [0, 1, 2, 3, 4, 5, 6, 7].map((i) => new THREE.Vector3((i & 1 ? box.extent[0] : 0) + (i & 2 ? (i & 1 ? end : start) : 0), i & 2 ? box.extent[1] : 0, i & 4 ? box.extent[2] : 0).applyMatrix4(matrix));
  };
  const modelOf = (objects: readonly Row[]): Model => {
    const model = new Model();
    for (const o of objects) {
      if (o.solid) solidModel(o.id, solidOf(o.solid), model);
      if (o.points || o.solid) continue;
      const built = construct("construct.parts", { parts: [{ origin: o.origin, extent: o.extent, yaw: o.yaw ?? 0 }], typology: o.typology, attributes: {} }, model, M);
      applyModelDiff(model, built.diff);
      const made = built.objects[0]!.after!;
      applyObjectChanges(model, [{ id: o.id, before: null, after: { ...made, id: o.id, attributes: { ...made.attributes, ...(o.openings ? { openings: o.openings } : {}) } } }], "after");
    }
    return model;
  };

  describe("interaction expressions", () => {
    for (const folder of ["🧮️expression-operators", "🧩️expression-functions"]) {
      for (const row of read(folder).cases) {
        it(row.name, () => {
          if (row.expect.decodeError) {
            expect(isExpr(row.expr)).toBe(false);
            return;
          }
          expect(isExpr(row.expr)).toBe(true);
          near(evalExpr(row.expr, env(row.context, { event: row.event })), row.expect.value);
        });
      }
    }

    it("agrees with three on the vector functions", () => {
      const call = (name: string, ...values: unknown[]): any => evalExpr({ kind: "call", function: name, args: values.map((value) => ({ kind: "const", value })) } as Expr, env());
      const [a, b, p]: Vec3[] = [[1, 2, 3], [4, -1, 0.5], [2, 7, 1]];
      const va = new THREE.Vector3(...a!);
      const vb = new THREE.Vector3(...b!);
      near(call("cross", a, b), va.clone().cross(vb).toArray());
      near(call("normalize", a), va.clone().normalize().toArray());
      near(call("distance", a, b), va.distanceTo(vb));
      near(call("rotateZ", a, 0.7), va.clone().applyAxisAngle(new THREE.Vector3(0, 0, 1), 0.7).toArray());
      near(call("projectOnSegment", p, a, b), new THREE.Line3(va, vb).closestPointToPoint(new THREE.Vector3(...p!), true, new THREE.Vector3()).toArray());
      const ring = [[0, 0, 0], [4, 0, 0], [4, 3, 0], [2, 1, 0]];
      near(call("polygonArea", ring), Math.abs(THREE.ShapeUtils.area(ring.map(([x, y]) => new THREE.Vector2(x, y)))));
    });
  });

  describe("interaction definitions", () => {
    const c = (value: unknown): Expr => ({ kind: "const", value });
    const ref = (name: string): Expr => ({ kind: "definition", name });
    const n: Expr = { kind: "path", root: "context", segments: [{ kind: "field", name: "n" }] };
    const document = (definitions: unknown, position: unknown = ref("b")): Row => ({
      schema: "spatial.interaction",
      id: "test.definitions",
      version: "1",
      definitions,
      machine: { initial: "s", states: [{ name: "s" }] },
      display: { states: [{ state: "s", items: [{ kind: "point", id: "p", position }] }] },
      commit: { operation: { kind: "action", action: "command.finish" } },
    });
    const twice = [
      { name: "a", value: n },
      { name: "b", value: { kind: "vector", x: ref("a"), y: ref("a"), z: ref("a") } },
    ];

    it("admits earlier references only", () => {
      expect(parseInteractionSpec(document(twice))).not.toBeNull();
      expect(parseInteractionSpec(document([...twice].reverse()))).toBeNull();
      expect(parseInteractionSpec(document([twice[0], twice[0]], ref("a")))).toBeNull();
      expect(parseInteractionSpec(document([{ name: "a", value: ref("a") }], ref("a")))).toBeNull();
      expect(parseInteractionSpec(document(twice, ref("missing")))).toBeNull();
      expect(parseInteractionSpec(document(undefined, ref("a")))).toBeNull();
    });

    it("evaluates once per pass and again in the next pass", () => {
      const spec = parseInteractionSpec(document(twice))!;
      let reads = 0;
      let current = 1;
      const context = {
        get n() {
          reads++;
          return current;
        },
      };
      const pass = (): ExprEnv => ({ context, preview: M, definitions: interactionDefinitions(spec) });
      const one = pass();
      near(evalExpr(ref("b"), one), [1, 1, 1]);
      near(evalExpr(ref("a"), one), 1);
      expect(reads).toBe(1);
      current = 2;
      near(evalExpr(ref("b"), pass()), [2, 2, 2]);
      expect(reads).toBe(2);
      expect(resolveDisplay(spec, "s", { n: 3 }, M).items[0]?.params?.position).toEqual([3, 3, 3]);
    });

    it("hides outer variables from a definition", () => {
      const definitions = new Map<string, Expr>([["outer", { kind: "var", name: "i" }]]);
      const expr: Expr = { kind: "sequence", count: c(2), index: "i", item: ref("outer") };
      expect(evalExpr(expr, env({}, { definitions }))).toEqual([null, null]);
    });
  });

  describe("named definition fixtures", () => {
    for (const row of read("🏷️named-definitions").cases) {
      it(row.name, async () => {
        const effects = (row.effects ?? [{ mutation: "assign", target: { root: "context", segments: [{ kind: "field", name: "result" }] }, value: row.expr }]) as Parameters<typeof applyEffectAsync>[0][];
        const spec = parseInteractionSpec({
          schema: "spatial.interaction",
          id: "test.definitions",
          version: "1",
          definitions: row.definitions,
          machine: { initial: "s", states: [{ name: "s", on: [{ event: "confirm", transitions: [{ effects }] }] }] },
          commit: { operation: { kind: "action", action: "command.finish" } },
        });
        if (row.expect.decodeError) {
          expect(spec).toBeNull();
          return;
        }
        expect(spec).not.toBeNull();
        const context = structuredClone(row.context ?? {}) as Row;
        for (const effect of effects) await applyEffectAsync(effect, context, { kind: "confirm", ...row.event }, M as unknown as SpatialKernel, new Model(), undefined, M, null, interactionDefinitions(spec!));
        if (row.effects) near(context, row.expect.context);
        else near(context.result, row.expect.value);
      });
    }
  });

  describe("scene effects", () => {
    const levelOf = (effect: Row) => (effect.above ? { above: effect.above.value as number } : effect.below ? { below: effect.below.value as number } : undefined);
    const fixture = read("🧲️scene-effects");
    for (const row of fixture.cases) {
      it(row.name, async () => {
        const scene = fixture.scenes![row.scene]!;
        if (row.pointerAxis) {
          const length = Math.hypot(...(row.pointerAxis.direction as Vec3));
          const drag = { origin: row.pointerAxis.origin as Vec3, axis: (row.pointerAxis.direction as number[]).map((part) => part / length) as unknown as Vec3 };
          const model = modelOf(scene.objects);
          setSceneGrid(model, scene.grid ?? null);
          const context: Row = {};
          await applyEffectAsync(row.effect as Parameters<typeof applyEffectAsync>[0], context, { kind: "confirm" }, undefined, model, undefined, M, null, new Map(), drag);
          near(context.result, row.expect.result);
          return;
        }
        const point = evalExpr(row.effect.point, env(row.context)) as Vec3 | null;
        const tolerance = evalExpr(row.effect.tolerance, env(row.context)) as number | null;
        const valid = Array.isArray(point) && point.length === 3 && point.every((value) => typeof value === "number") && typeof tolerance === "number";
        const index = buildSceneIndex(scene.objects.map(elementOf), scene.grid ?? null);
        const result = valid ? (row.effect.mutation === "scene.snap" ? index.snap(point, tolerance) : index.host(point, row.effect.typologies, tolerance, row.effect.by === "footprint", levelOf(row.effect))) : null;
        near(result, row.expect.result);
      });
    }

    it("reads the same hosts from a model as from the authored boxes", () => {
      for (const row of fixture.cases.filter((entry) => entry.effect.mutation === "scene.host" && entry.expect.result)) {
        const scene = fixture.scenes![row.scene]!;
        const index = buildSceneIndex(sceneElements(modelOf(scene.objects)), scene.grid ?? null);
        near(index.host(row.effect.point.value, row.effect.typologies, row.effect.tolerance.value, row.effect.by === "footprint", levelOf(row.effect)), row.expect.result);
      }
    });

    it("measures a footprint as the box three builds", () => {
      const slab = { id: "s", typology: "t", origin: [1, 2, 0], extent: [6, 3, 0.2], yaw: 0.6 };
      const index = buildSceneIndex([elementOf(slab)], null);
      const matrix = new THREE.Matrix4().makeRotationZ(slab.yaw).setPosition(slab.origin[0]!, slab.origin[1]!, 0);
      const box = new THREE.Box2(new THREE.Vector2(0, 0), new THREE.Vector2(6, 3));
      for (const [u, v] of [[3, 1.5], [3, 3.4], [-0.3, -0.4], [6.5, 1], [2, -0.2]] as const) {
        const point = new THREE.Vector3(u, v, 0).applyMatrix4(matrix).toArray() as Vec3;
        const gap = box.distanceToPoint(new THREE.Vector2(u, v));
        expect(index.host(point, ["t"], gap + 1e-6, true)?.id, `${u} ${v}`).toBe("s");
        if (gap > 1e-3) expect(index.host(point, ["t"], gap - 1e-3, true), `${u} ${v}`).toBeNull();
      }
    });
  });

  describe("display items", () => {
    it("fills a concave outline in any plane with the triangles three covers", () => {
      const flat = [[0, 0], [4, 0], [4, 3], [2, 1], [0, 3]] as const;
      const area = (rows: readonly number[][], outline: readonly Vec3[]) => rows.reduce((sum, [a, b, c]) => sum + new THREE.Triangle(new THREE.Vector3(...outline[a!]!), new THREE.Vector3(...outline[b!]!), new THREE.Vector3(...outline[c!]!)).getArea(), 0);
      const expected = THREE.ShapeUtils.triangulateShape(flat.map(([u, v]) => new THREE.Vector2(u, v)), []);
      for (const place of [(u: number, v: number): Vec3 => [u, v, 0], (u: number, v: number): Vec3 => [2, u, v], (u: number, v: number): Vec3 => [v, 1, u]])
        for (const corners of [flat, [...flat].reverse()]) {
          const outline = corners.map(([u, v]) => place(u, v));
          const made = triangulateOutline(outline);
          const triples = Array.from({ length: made.length / 3 }, (_, at) => made.slice(3 * at, 3 * at + 3));
          expect(triples).toHaveLength(expected.length);
          near(area(triples, outline), Math.abs(THREE.ShapeUtils.area(flat.map(([u, v]) => new THREE.Vector2(u, v)))));
        }
    });
    for (const row of read("🖼️display-items").cases) {
      it(row.name, () => {
        const spec = { machine: { states: [{ name: "s" }] }, display: { states: [{ state: "s", items: [row.item as DisplayItemSpec] }] } } as unknown as InteractionSpec;
        const items = resolveDisplay(spec, "s", structuredClone(row.context ?? {}), M).items;
        const { visible, text, ...expected } = row.expect;
        expect(items.length).toBe(visible ? 1 : 0);
        if (!visible) return;
        const params = items[0]!.params as Row;
        const { rows, items: tags, ...members } = expected;
        if (tags) near(params.items.map((tag: Row) => ({ ...tag, text: { en: formatMarker(tag.value, "en"), de: formatMarker(tag.value, "de") } })), tags);
        near(params, members);
        const written = (language: "en" | "de"): string =>
          row.item.kind === "label"
            ? formatDisplayText(parseLocalizedLabel(params.text)!, params.values as Record<string, DisplayValue> | undefined, "native", language)
            : formatQuantity(row.item.kind === "angle" ? Math.abs(params.value) : params.value, params.quantity, language, params.precision);
        if (text) expect({ en: written("en"), de: written("de") }).toEqual(text);
        if (rows) near(params.rows.map((entry: Row) => ({ ...entry, text: { en: formatQuantity(entry.value, entry.quantity, "en", entry.precision), de: formatQuantity(entry.value, entry.quantity, "de", entry.precision) } })), rows);
      });
    }

    it("offsets a dimension to the left in plan, as three does", () => {
      const [from, to]: Vec3[] = [[1, 1, 0], [4, 5, 0]];
      const left = new THREE.Vector3(3, 4, 0).normalize().applyAxisAngle(new THREE.Vector3(0, 0, 1), Math.PI / 2).multiplyScalar(0.3);
      near(dimensionOffset(0.3, from!, to!), left.toArray());
    });

    it("rounds half to even on the exact binary value", () => {
      expect([0.125, 0.375, 2.675, -0.0001].map((value) => formatQuantity(value, "length", "en"))).toEqual(["0.12 m", "0.38 m", "2.67 m", "0.00 m"]);
    });

    it("writes live values as words in both languages, never by colour alone", () => {
      const model: DisplayModel = {
        items: [
          { kind: "readout", id: "r", params: { rows: [{ id: "a", label: { native: { en: "Rise", de: "Steigung" }, reuse: { en: "Rise", de: "Steigung" } }, value: 0.175, quantity: "length", precision: 3, tone: "error" }] } },
          { kind: "dimension", id: "d", params: { value: 4.5, quantity: "length" } },
        ],
      };
      expect(readoutLines(model, "native", "en").map((line) => `${line.name}: ${line.text}`)).toEqual(["Rise: ✕ Error: 0.175 m", "Length: 4.50 m"]);
      expect(readoutLines(model, "native", "de").map((line) => `${line.name}: ${line.text}`)).toEqual(["Steigung: ✕ Fehler: 0,175 m", "Länge: 4,50 m"]);
    });
  });

  describe("construct commits", () => {
    const fixture = read("🧱️commits");
    const footprint = (model: Model, object: Row): number[][] =>
      Object.values(object.primitives as Row).flatMap((solid) => [...solidVertices(model, solid as string).values()].map((v) => [...v]));
    const sorted = (points: readonly (readonly number[])[]): number[][] => [...points].map((p) => p.map((v) => Math.round(v * 1e6) / 1e6 + 0)).sort((a, b) => a[0]! - b[0]! || a[1]! - b[1]! || a[2]! - b[2]!);
    for (const row of fixture.cases) {
      it(row.name, () => {
        const model = modelOf(row.scene.objects);
        const context = structuredClone(row.context ?? {});
        const pass = env(context);
        const params = Object.fromEntries(Object.entries(row.operation.params as Record<string, Expr>).map(([key, expr]) => [key, evalExpr(expr, pass)]));
        const run = () => construct(row.operation.action as ConstructAction, params, model, M, row.produces);
        if (!row.expect.accepted) {
          expect(run).toThrow(CommitRefusal);
          return;
        }
        const built = run();
        applyModelDiff(model, built.diff);
        applyObjectChanges(model, built.objects, "after");
        const created = built.objects.filter((change) => !change.before).map((change) => change.after!);
        expect(created.length).toBe(row.expect.objects.length);
        row.expect.objects.forEach((box: Row, i: number) => {
          expect(created[i]!.typology).toBe(box.typology);
          near(sorted(footprint(model, created[i]!)), sorted(corners(box).map((v) => v.toArray())));
          if (row.expect.attributes) near(created[i]!.attributes, row.expect.attributes);
        });
        if (row.expect.hostId) {
          const host = model.objects[row.expect.hostId]!;
          const scene = row.scene.objects[0];
          const inverse = new THREE.Matrix4().makeRotationZ(scene.yaw ?? 0).setPosition(scene.origin[0], scene.origin[1], scene.origin[2]).invert();
          const share = (value: number) => Math.min(1, Math.max(0, value));
          const recorded = (row.expect.openings as Row[]).map((opening) => {
            const local = new THREE.Box3().setFromPoints(corners(opening).map((corner) => corner.applyMatrix4(inverse)));
            return { from: share(local.min.x / scene.extent[0]), to: share(local.max.x / scene.extent[0]), sill: share(local.min.z / scene.extent[2]), head: share(local.max.z / scene.extent[2]) };
          });
          near((host.attributes?.openings ?? []) as unknown, [...(scene.openings ?? []), ...recorded]);
          const volume = (points: readonly THREE.Vector3[]) => new THREE.Box3().setFromPoints([...points]);
          const size = (box: THREE.Box3) => (box.isEmpty() ? 0 : box.getSize(new THREE.Vector3()).toArray().reduce((product, side) => product * side, 1));
          const before = volume(corners(row.scene.objects[0]));
          const removed = (row.expect.openings as Row[]).reduce((sum, opening) => sum + size(before.clone().intersect(volume(corners(opening)))), 0);
          const left = Object.values(host.primitives as Row).reduce((sum: number, solid) => sum + size(volume([...solidVertices(model, solid as string).values()].map((v) => new THREE.Vector3(...v)))), 0);
          near(left, size(before) - removed);
        }
      });
    }
  });

  describe("runtime", () => {
    const c = (value: unknown): Expr => ({ kind: "const", value });
    const path = (name: string): Expr => ({ kind: "path", root: "context", segments: [{ kind: "field", name }] });
    const target = (name: string) => ({ root: "context", segments: [{ kind: "field", name }] });

    it("runs a declared set.length handler and commits parts as one undoable step", async () => {
      const spec = parseInteractionSpec({
        schema: "spatial.interaction",
        id: "test.construct",
        version: "1",
        definitions: [{ name: "extent", value: { kind: "vector", x: path("length"), y: c(0.2), z: c(2.7) } }],
        machine: {
          initial: "length",
          states: [
            { name: "length", on: [{ event: "set.length", transitions: [{ target: "ready", effects: [{ mutation: "assign", target: target("length"), value: { kind: "path", root: "event", segments: [{ kind: "field", name: "value" }] } }] }] }] },
            { name: "ready", on: [{ event: "confirm", transitions: [{ target: "committed" }] }] },
            { name: "committed", final: true },
          ],
        },
        commit: {
          operation: {
            kind: "action",
            action: "construct.parts",
            params: {
              parts: { kind: "list", items: [{ kind: "object", fields: { origin: c([0, 0, 0]), extent: { kind: "definition", name: "extent" } } }] },
              typology: c("building.building.wall"),
              attributes: { kind: "object", fields: { length: path("length") } },
            },
          },
        },
      })!;
      expect(spec).not.toBeNull();
      const document = { model: new Model(), nodes: [] };
      const history = new DocumentHistory();
      const runtime = createInteractionRuntime(spec, { kernel: M as unknown as SpatialKernel, previewKernel: M, mode: "fast", document, history });
      await runtime.send({ kind: "set.length", value: 3 });
      if (runtime.getSnapshot().state === "ready") await runtime.send({ kind: "confirm" });
      const walls = () => Object.values(document.model.objects).filter((object) => object.typology === "building.building.wall");
      expect(walls().length).toBe(1);
      expect(walls()[0]!.attributes?.length).toBe(3);
      history.undo(document);
      expect(walls().length).toBe(0);
      expect(Object.keys(document.model.solids).length).toBe(0);
      history.redo(document);
      expect(walls().length).toBe(1);
    });
  });

  describe("second vocabulary", () => {
    const fixture = read("🪜️second-vocabulary") as unknown as { scene: { objects: Row[] }; cases: Row[] };
    const curves = chainCurves(fixture.scene.objects.filter((o) => o.points).map((o) => ({ id: o.id as string, ...(o.object ? { object: o.object as string } : {}), points: o.points as Vec3[] })));
    const verticesOf = (o: Row): Vec3[] => (o.points ? o.points : corners(o).map((v) => [v.x, v.y, v.z] as Vec3));
    const order = [0, 1, 3, 2, 4, 5, 7, 6];
    const checks: Record<string, (row: Row) => Promise<void> | void> = {
      rise: (row) => {
        const part = parseBoxParts([row.part])?.[0] ?? null;
        if (row.expect === null) {
          expect(part).toBeNull();
          return;
        }
        const made = boxPartCorners(part!);
        near(made.map((c) => c[2]), row.expect.cornerHeights);
        const model = new Model();
        applyModelDiff(model, construct("construct.parts", { parts: [row.part], typology: "t", attributes: {} }, model, M).diff);
        const built = Object.values(model.vertices).map((v) => new THREE.Vector3(...v.position));
        for (const corner of made) expect(built.some((v) => v.distanceTo(new THREE.Vector3(...corner)) < 1e-9)).toBe(true);
        const faces = [[0, 3, 2, 1], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]];
        const volume = faces.flatMap(([a, b, c, d]) => [[a, b, c], [a, c, d]]).reduce((sum, [a, b, c]) => sum + new THREE.Vector3(...made[a!]!).dot(new THREE.Vector3(...made[b!]!).cross(new THREE.Vector3(...made[c!]!))) / 6, 0);
        near(volume, row.expect.volume);
      },
      wires: (row) => near(distinctWires(curves, row.selection), row.expect),
      when: (row) => {
        const spec = { guards: row.guards } as unknown as InteractionSpec;
        const offered = offeredEntryRows(spec, row.rows as { state: string; when?: string; event: string }[], row.state, row.context).map((entry) => entry.event);
        near(offered, row.expect.offered);
        expect(offered[0] ?? null).toBe(row.expect.bare);
      },
      expression: (row) => {
        expect(isExpr(row.expr)).toBe(true);
        near(evalExpr(row.expr, env(row.context)), row.expect);
      },
      repeats: (row) => expect(commitRepeats(row.repeat, env(row.context))).toBe(row.expect),
      keys: (row) => expect(brokenKeyStates(row.states)).toEqual(row.expect),
      repeat: async (row) => {
        const spec = parseInteractionSpec(row.spec)!;
        expect(spec).not.toBeNull();
        const runtime = createInteractionRuntime(spec, { kernel: M as unknown as SpatialKernel, previewKernel: M, mode: "fast", document: { model: new Model(), nodes: [] } });
        const restart = runtime as unknown as { sm: { getContext(): Row }; restart(): Promise<void> };
        Object.assign(restart.sm.getContext(), structuredClone(row.context));
        await restart.restart();
        expect(runtime.getSnapshot().state).toBe(row.expect.state);
        expect(runtime.getSnapshot().context).toEqual(row.expect.context);
      },
      commit: (row) => {
        const { resolved, refused } = resolveCommitParams(row.action, row.params);
        expect(refused).toEqual(row.expect.refused);
        const { moved, ...expected } = row.expect.resolved;
        near(resolved, expected);
        expect(Object.keys(resolved).sort()).toEqual(Object.keys(expected).sort());
        for (const [id, points] of Object.entries((moved ?? {}) as Record<string, Vec3[]>)) {
          const object = fixture.scene.objects.find((o) => o.id === id)!;
          const vertices = verticesOf(object);
          const made = (object.points ? vertices : order.map((i) => vertices[i]!)).map((point) => transformPoint(row.action, resolved, point));
          near(made, points);
        }
      },
    };
    for (const row of fixture.cases) it(`${row.kind}: ${row.name}`, () => checks[row.kind]!(row));

    it("moves points as three does", () => {
      const point = new THREE.Vector3(3, 1, 2);
      const turned = point.clone().sub(new THREE.Vector3(1, 0, 0)).applyAxisAngle(new THREE.Vector3(0, 0, 1), 0.7).add(new THREE.Vector3(1, 0, 0));
      near(transformPoint("transform.rotate", { center: [1, 0, 0], angle: 0.7 }, [3, 1, 2]), turned.toArray());
      const normal = new THREE.Vector3(-1, 1, 0).normalize();
      near(transformPoint("transform.mirror", { start: [0, 0, 0], end: [1, 1, 0] }, [3, 1, 2]), point.clone().reflect(normal).toArray());
    });
  });

  describe("tool figures", () => {
    const root = fileURLToPath(new URL(ASSETS, import.meta.url));
    const files = existsSync(root) ? (readdirSync(root, { recursive: true }) as string[]).filter((file) => file.includes("🕹️interactions") && file.endsWith(".json")) : [];
    const specOf = (tool: string): InteractionSpec => {
      const file = files.find((path) => path.endsWith(`${tool}.json`))!;
      return parseInteractionSpec(JSON.parse(readFileSync(`${root}/${file}`, "utf8")))!;
    };
    const sceneOf = (objects: readonly Row[]): Model => {
      const model = modelOf(objects);
      for (const o of objects) {
        if (!o.points) continue;
        const vertices = (o.points as Vec3[]).map((position, i) => ({ id: `${o.id}-v${i}`, position }));
        const edges = vertices.slice(1).map((vertex, i) => ({ id: `${o.id}-e${i}`, vertexIds: [vertices[i]!.id, vertex.id] }));
        const surface = (o.typology as string).startsWith("surface.");
        const wire = surface ? `${o.id}-w` : o.id;
        applyModelDiff(model, { vertices: { added: vertices }, edges: { added: edges }, wires: { added: [{ id: wire, edgeIds: edges.map((edge) => edge.id) }] }, ...(surface ? { faces: { added: [{ id: o.id, wireIds: [wire] }] } } : {}) } as unknown as Parameters<typeof applyModelDiff>[1]);
        applyObjectChanges(model, [{ id: o.id, before: null, after: { id: o.id, typology: o.typology, primitives: surface ? { face: o.id } : { wire }, attributes: {} } as never }], "after");
      }
      return model;
    };
    class FigureKernel extends BrepjsKernel {
      override async executeCommandDiff() {
        return { diff: { vertices: { added: [{ id: "figure-result" as never, position: [0, 0, 0] as Vec3 }] } } };
      }
    }
    const figureKernel = new FigureKernel() as unknown as SpatialKernel;
    const targetOf = (model: Model, id: string) => {
      const solid = Object.values(model.objects[id]?.primitives ?? {}).map(String).find((primitive) => Object.prototype.hasOwnProperty.call(model.solids, primitive));
      return solid ? { kind: "solid" as const, id: solid, editable: true } : { kind: Object.prototype.hasOwnProperty.call(model.faces, id) ? ("face" as const) : ("wire" as const), id, editable: true };
    };

    for (const row of read("🔢️figures").cases) {
      it(`${row.tool}: ${row.name}`, async () => {
        const model = sceneOf(row.scene.objects ?? []);
        setSceneGrid(model, row.scene.grid ?? null);
        const runtime = createInteractionRuntime(specOf(row.tool), { kernel: figureKernel, previewKernel: M, mode: "fast", document: { model, nodes: [] } });
        await runtime.send({ kind: "start" });
        for (const [kind, argument] of row.events as [string, unknown?][]) {
          if (kind === "selection.changed") await runtime.send({ kind, targets: (argument as (string | Row)[]).map((pick) => (typeof pick === "string" ? targetOf(model, pick) : { ...pickedTarget(model, pick), editable: true })) });
          else if (kind === "result") runtime.setResult({ value: argument as Row });
          else if (kind === "press") await runtime.press(argument as Pointer);
          else if (kind === "release") await runtime.release(argument as Pointer);
          else if (kind.startsWith("pointer.")) await runtime.send({ kind, ...pointerPayload(Array.isArray(argument) ? { point: argument as unknown as Vec3 } : (argument as Pointer)) });
          else if (typeof argument === "object" && argument !== null && "until" in argument) {
            for (let sent = 0; sent < 10 && runtime.getSnapshot().state !== argument.until; sent++) await runtime.send({ kind });
            expect(runtime.getSnapshot().state, `${kind} until ${String(argument.until)}`).toBe(argument.until);
          } else await runtime.send({ kind, value: argument });
        }
        const snapshot = runtime.getSnapshot();
        const items = snapshot.display.items as readonly Row[];
        const figure = (name: string): unknown => {
          if (name === "state") return snapshot.state;
          if (name.startsWith("commit:")) {
            const spec = specOf(row.tool);
            const expression = spec.commit.operation.params![name.slice("commit:".length)]!;
            const value = evalExpr(expression, { context: snapshot.context, preview: M, definitions: interactionDefinitions(spec) });
            const owner = (id: string) => Object.values(model.objects).find((object) => Object.values(object.primitives ?? {}).map(String).includes(id))?.id ?? id;
            return Array.isArray(value) ? value.map((entry) => owner(typeof entry === "string" ? entry : ((entry as Row).id as string))).join(",") : value;
          }
          const [kind, id] = name.includes(":") ? name.split(":") : ["row", name];
          if (kind === "row") return items.flatMap((item) => item.params?.rows ?? []).find((entry: Row) => entry.id === id)?.value;
          const params = items.find((item) => item.id === id)?.params;
          if (kind === "angle") return params && (Math.abs(params.value) * 180) / Math.PI;
          if (kind === "volume") return params?.parts.reduce((sum: number, part: Row) => sum + boxPartVolume(part as BoxPart), 0);
          return params?.value;
        };
        for (const [name, expected] of Object.entries(row.figures as Record<string, unknown>)) {
          const [value, tolerance] = expected as [unknown, number];
          if (name === "state" && value === "committed" && specOf(row.tool).commit.operation.action in UNBUILT_ACTIONS) expect(snapshot.lastResponse?.errors.map((error) => error.code), name).toEqual(["interaction.commitRefused"]);
          else if (typeof value !== "number") expect(figure(name) ?? null, name).toEqual(value);
          else {
            expect(typeof figure(name), name).toBe("number");
            expect(Math.abs((figure(name) as number) - value), `${name}: ${figure(name)} vs ${value}`).toBeLessThanOrEqual(tolerance);
          }
        }
      });
    }

    const commits = JSON.parse(readFileSync(fileURLToPath(new URL("../../../🕹️interaction/🧪️tests/🧫️fixtures/🧾️interaction-commits/🔣️.json", import.meta.url)), "utf8")) as { scene: { objects: Row[]; wires: Row[] }; cases: Row[] };
    const PLACEMENT = /^(building\.(building|wall|mushroomcolumn)\.place|structure\.(structure|linefem|solidfem|surfacefem)\.construct|energy\.energy\.construct(ExternalWall|Hull|Roof|Windows))/;
    const placements = commits.cases.filter((row) => PLACEMENT.test(row.interaction));
    const trapezoidCorners = (part: Row): number[][] => {
      const [width, depth, height] = part.extent as Vec3;
      const [start, end] = (part.mitre ?? [0, 0]) as [number, number];
      const matrix = new THREE.Matrix4().makeRotationZ(part.yaw ?? 0).setPosition(...(part.origin as Vec3));
      return [0, height].flatMap((w) => [[0, 0], [width, 0], [width + end, depth], [start, depth]].map(([u, v]) => new THREE.Vector3(u, v, w).applyMatrix4(matrix).toArray()));
    };
    const rounded = (points: readonly (readonly number[])[]): number[][] => [...points].map((p) => p.map((v) => Math.round(v * 1e5) / 1e5 + 0)).sort((a, b) => a[0]! - b[0]! || a[1]! - b[1]! || a[2]! - b[2]!);
    const verticesOfObject = (model: Model, id: string): Vec3[] => Object.values(model.objects[id]!.primitives as Row).flatMap((solid) => [...solidVertices(model, solid as string).values()] as Vec3[]);

    it("replays every placement tool that builds parts", () => {
      expect(new Set(placements.map((row) => row.interaction)).size).toBe(24);
    });

    for (const [index, row] of placements.entries()) {
      it(`commits the solids three computes: ${row.interaction} #${index}`, async () => {
        const model = sceneOf([...commits.scene.objects, ...commits.scene.wires.map((wire) => ({ ...wire, typology: "spatial.shape.curve.polyline" }))]);
        attachSceneIndex(model, buildSceneIndex([], null));
        const scene = new Set(Object.keys(model.objects));
        const document = { model, nodes: [] };
        const made = (): string[] => Object.keys(model.objects).filter((id) => !scene.has(id));
        const drive = async (interaction: string, steps: readonly Row[]) => {
          const runtime = createInteractionRuntime(loadSpatialInteraction(interaction)!, { kernel: figureKernel, previewKernel: M, mode: "fast", document });
          if (steps[0]?.event !== "start") await runtime.send({ kind: "start" });
          for (const step of steps) {
            if (step.select) await runtime.send({ kind: "selection.changed", targets: (step.select as string[]).map((id) => targetOf(model, id)) });
            else if (step.point) await runtime.send({ kind: step.event, point: step.point as Vec3 });
            else await runtime.send({ kind: step.event, value: step.value });
          }
        };
        for (const step of (row.prelude ?? []) as Row[]) await drive(step.interaction, step.steps);
        const before = new Set(made());
        await drive(row.interaction, row.steps);
        if (row.expect.objects) {
          const created = made().filter((id) => !before.has(id));
          expect(created.length).toBe(row.expect.created);
          (row.expect.objects as Row[]).forEach((part, i) => {
            expect(model.objects[created[i]!]!.typology).toBe(part.typology);
            near(rounded(verticesOfObject(model, created[i]!)), rounded(trapezoidCorners(part)));
          });
        }
        if (row.expect.bounds) {
          const box = new THREE.Box3().setFromPoints(made().flatMap((id) => verticesOfObject(model, id)).map((v) => new THREE.Vector3(...v)));
          const [low, high] = row.expect.bounds as [Vec3, Vec3];
          for (const [found, wanted] of [[box.min, low], [box.max, high]] as const) found.toArray().forEach((value, axis) => expect(Math.abs(value - wanted[axis]!)).toBeLessThanOrEqual(1e-4));
        }
      });
    }
  });

  describe("mitred parts", () => {
    const part = { origin: [1, 2, 0], extent: [4, 0.3, 3], yaw: 0.5, mitre: [-0.2, 0.4] };

    it("has the footprint three computes, and the exact volume", () => {
      const parsed = parseBoxParts([part])![0]!;
      const matrix = new THREE.Matrix4().makeRotationZ(part.yaw).setPosition(1, 2, 0);
      const footprint: [number, number][] = [[0, 0], [4, 0], [4.4, 0.3], [-0.2, 0.3]];
      const expected = [0, 3].flatMap((w) => footprint.map(([u, v]) => new THREE.Vector3(u, v, w).applyMatrix4(matrix).toArray()));
      near(boxPartCorners(parsed), expected);
      const area = Math.abs(THREE.ShapeUtils.area(footprint.map(([u, v]) => new THREE.Vector2(u, v))));
      near(boxPartVolume(parsed), area * 3);
    });

    it("commits the same corners and records the host frame", () => {
      const built = construct("construct.parts", { parts: [part], typology: "t", attributes: {} }, new Model(), M);
      const committed = (built.diff.vertices!.added ?? []).map((v) => new THREE.Vector3(...v.position));
      for (const corner of boxPartCorners(parseBoxParts([part])![0]!)) expect(committed.some((v) => v.distanceTo(new THREE.Vector3(...corner)) < 1e-9)).toBe(true);
      expect(built.diff.solids!.added![0]).not.toHaveProperty("solid");
      expect((built.objects[0]!.after!.attributes!.hostFrame as Row).thickness).toBe(0.3);
    });

    it("keeps the mitred ends of a wall it cuts", () => {
      const model = new Model();
      const wall = construct("construct.parts", { parts: [{ origin: [0, 0, 0], extent: [4, 0.3, 3], yaw: 0, mitre: [0.3, -0.3] }], typology: "t" }, model, M);
      applyModelDiff(model, wall.diff);
      applyObjectChanges(model, wall.objects, "after");
      const hostId = wall.objects[0]!.id;
      const cut = construct("construct.hosted", { hostId, openings: [{ origin: [1, -0.15, 0], extent: [1, 0.6, 2], yaw: 0 }] }, model, M);
      applyModelDiff(model, cut.diff);
      applyObjectChanges(model, cut.objects, "after");
      const points = Object.values(model.vertices).map((v) => v.position);
      for (const corner of [[0, 0, 0], [4, 0, 0], [3.7, 0.3, 0], [0.3, 0.3, 0]]) expect(points.some((p) => new THREE.Vector3(...p).distanceTo(new THREE.Vector3(...(corner as unknown as Vec3))) < 1e-9)).toBe(true);
    });

    it("drops a part without a positive far edge", () => {
      expect(parseBoxParts([{ ...part, mitre: [4, 0] }])).toBeNull();
    });
  });

  describe("existing openings and a common height", () => {
    const wall = () => {
      const model = new Model();
      const built = construct("construct.parts", { parts: [{ origin: [0, 0, 0], extent: [4, 0.3, 1], yaw: 0 }], typology: "t", height: 3 }, model, M);
      applyModelDiff(model, built.diff);
      applyObjectChanges(model, built.objects, "after");
      return { model, hostId: built.objects[0]!.id };
    };
    const cut = (model: Model, hostId: string, from: number) => {
      const made = construct("construct.hosted", { hostId, openings: [{ origin: [from, -0.15, 0], extent: [1, 0.6, 1.5], yaw: 0 }] }, model, M);
      applyModelDiff(model, made.diff);
      applyObjectChanges(model, made.objects, "after");
    };

    it("builds every part at the common height", () => {
      expect(parseBoxParts([{ origin: [0, 0, 0], extent: [2, 1, 0] }], 2.5)![0]!.extent).toEqual([2, 1, 2.5]);
    });

    it("records openings as fractions, refuses an overlap and accepts a touching one", () => {
      const { model, hostId } = wall();
      cut(model, hostId, 1);
      expect(model.objects[hostId]!.attributes!.openings).toEqual([{ from: 0.25, to: 0.5, sill: 0, head: 0.5 }]);
      expect(() => cut(model, hostId, 1.5)).toThrow(CommitRefusal);
      cut(model, hostId, 2);
      expect((model.objects[hostId]!.attributes!.openings as unknown[]).length).toBe(2);
    });

    it("has the overlap test three's boxes agree with, where touching is allowed", () => {
      const openings = [{ from: 1, to: 2, sill: 0, head: 1.5 }];
      const hole = new THREE.Box2(new THREE.Vector2(1, 0), new THREE.Vector2(2, 1.5));
      for (const [from, to, sill, head] of [[1.5, 3, 1, 2], [2, 3, 0, 1], [0, 1, 0, 1], [1, 2, 1.5, 2], [1.2, 1.4, 0.5, 1]] as const) {
        const shared = hole.clone().intersect(new THREE.Box2(new THREE.Vector2(from, sill), new THREE.Vector2(to, head)));
        const area = shared.isEmpty() ? 0 : shared.getSize(new THREE.Vector2()).x * shared.getSize(new THREE.Vector2()).y;
        expect(evalExpr({ kind: "call", function: "overlaps", args: [openings, from, to, sill, head].map((value) => ({ kind: "const", value })) } as unknown as Expr, { context: {}, preview: M })).toBe(area > 1e-12);
      }
    });
  });

  describe("free intervals", () => {
    const call = (name: string, ...args: unknown[]) => evalExpr({ kind: "call", function: name, args: args.map((value) => ({ kind: "const", value })) } as Expr, { context: {}, preview: M });
    const hole = (from: number, to: number, sill = 0, head = 2.2) => ({ from, to, sill, head });
    const free = (openings: unknown[], length = 6, sill = 0) => call("freeIntervals", openings, length, 1.135, sill, 2.135);

    it("gives the run starts of the contract's cases", () => {
      near(free([]), [[0, 4.865]]);
      near(free([hole(2.4, 3.6)]), [[0, 1.265], [3.6, 4.865]]);
      near(free([hole(3.6, 4.4), hole(2.4, 3.6)]), [[0, 1.265], [4.4, 4.865]]);
      near(free([hole(0.8, 1.6)], 2.4), []);
      near(free([hole(2.4, 3.6, 0, 0.8)], 6, 0.9), [[0, 4.865]]);
    });

    it("keeps only starts whose run three's boxes find free", () => {
      const openings = [hole(2.4, 3.6), hole(3.9, 4.4)];
      const intervals = free(openings) as [number, number][];
      const inside = (start: number) => intervals.some(([low, high]) => start >= low - 1e-9 && start <= high + 1e-9);
      const box = (from: number, to: number) => new THREE.Box2(new THREE.Vector2(from + 1e-6, 0), new THREE.Vector2(to - 1e-6, 1));
      for (let start = 0; start <= 4.865; start += 0.05) expect(inside(start), String(start)).toBe(!openings.some((o) => box(o.from, o.to).intersectsBox(box(start, start + 1.135))));
    });

    it("takes the lower of two equally near intervals", () => {
      near(call("nearestInterval", [[0, 1.265], [3.6, 4.865]], 2.4325), [0, 1.265]);
      expect(call("nearestInterval", [], 1)).toBeNull();
    });
  });

  describe("shared mitred parts", () => {
    const fixture = read("📐️mitred-parts");
    const footprintVolume = (points: readonly THREE.Vector3[]): number => {
      const low = Math.min(...points.map((p) => p.z));
      const height = Math.max(...points.map((p) => p.z)) - low;
      const ring = points.filter((p) => p.z - low <= 1e-9).map((p) => new THREE.Vector2(p.x, p.y));
      const centre = ring.reduce((sum, p) => sum.add(p), new THREE.Vector2()).divideScalar(ring.length);
      ring.sort((a, b) => a.clone().sub(centre).angle() - b.clone().sub(centre).angle());
      return Math.abs(THREE.ShapeUtils.area(ring)) * height;
    };
    for (const row of fixture.cases) {
      it(row.name, () => {
        if (row.kind === "refused") {
          expect(parseBoxParts([row.part])).toBeNull();
          return;
        }
        if (row.kind === "loop") {
          const parts = parseBoxParts(row.parts)!;
          parts.forEach((part, i) => {
            boxPartCorners(part).forEach((corner, at) => expect(new THREE.Vector3(...corner).distanceTo(new THREE.Vector3(...(row.expect.parts[i].corners[at] as Vec3)))).toBeLessThanOrEqual(fixture.tolerance!));
            expect(Math.abs(boxPartVolume(part) - row.expect.parts[i].volume)).toBeLessThanOrEqual(fixture.tolerance!);
          });
          return;
        }
        const model = new Model();
        const host = construct("construct.parts", { parts: [row.host], typology: row.host.typology }, model, M);
        applyModelDiff(model, host.diff);
        applyObjectChanges(model, host.objects, "after");
        const run = () => construct("construct.hosted", { hostId: host.objects[0]!.id, openings: [row.opening] }, model, M);
        if (!row.expect.accepted) {
          expect(run).toThrow(CommitRefusal);
          return;
        }
        const cut = run();
        applyModelDiff(model, cut.diff);
        applyObjectChanges(model, cut.objects, "after");
        const solids = Object.values(model.objects[host.objects[0]!.id]!.primitives).map(String);
        const volume = solids.reduce((sum, solid) => sum + footprintVolume([...solidVertices(model, solid).values()].map((v) => new THREE.Vector3(...v))), 0);
        expect(Math.abs(volume - row.expect.volume)).toBeLessThanOrEqual(fixture.tolerance!);
      });
    }
  });

  describe("shared selection measures", () => {
    const fixture = read("📏️selection-measures");
    for (const row of fixture.cases) {
      const object = row.object as Row;
      const build = object.points ? "curve" : object.typology.endsWith(".box") ? "box" : null;
      (build ? it : it.skip)(row.name, async () => {
        const model = new Model();
        const kernel = new BrepjsKernel() as unknown as SpatialKernel;
        let id: string;
        if (build === "curve") {
          const vertices = (object.points as Vec3[]).map((position, i) => ({ id: `v${i}`, position }));
          const edges = vertices.slice(1).map((vertex, i) => ({ id: `e${i}`, vertexIds: [`v${i}`, vertex.id] }));
          applyModelDiff(model, { vertices: { added: vertices }, edges: { added: edges }, wires: { added: [{ id: "w", edgeIds: edges.map((edge) => edge.id) }] } } as unknown as Parameters<typeof applyModelDiff>[1]);
          id = row.expect.kind === "edge" ? "e0" : "w";
        } else {
          const built = construct("construct.parts", { parts: [object], typology: object.typology }, model, M);
          applyModelDiff(model, built.diff);
          id = String(built.objects[0]!.after!.primitives.solid);
        }
        const [measured] = (await measuredTargets(model, [{ kind: row.expect.kind, id, editable: true }], kernel)) as readonly Row[];
        for (const member of ["length", "area", "volume", "normal"]) {
          if (row.expect[member] !== null) near(measured![member], row.expect[member], member);
          else if (member !== "length") expect(measured![member] ?? null, member).toBeNull();
        }
      });
    }
  });

  describe("sum", () => {
    const sum = (value: unknown) => evalExpr({ kind: "call", function: "sum", args: [{ kind: "const", value }] } as Expr, { context: {}, preview: M });

    it("adds numbers as three's dot product does, and refuses anything else", () => {
      expect(sum([1.5, -2, 4])).toBe(new THREE.Vector3(1.5, -2, 4).dot(new THREE.Vector3(1, 1, 1)));
      expect(sum([])).toBe(0);
      for (const bad of [null, [1, "2"], [1, null], 3]) expect(sum(bad)).toBeNull();
    });
  });

  describe("prompts and pointer revision", () => {
    const fixture = read("💬️prompts-and-revision");
    for (const row of fixture.cases) {
      it(row.name, async () => {
        if (row.kind === "prompts") {
          const shown = resolveDisplay(row.spec, "s", structuredClone(row.context), M).items.filter((item) => item.kind === "label").map((item) => item.id);
          expect(shown).toEqual(row.expect.shown);
          return;
        }
        const spec = parseInteractionSpec({
          schema: "spatial.interaction",
          id: "test.revision",
          version: "1",
          machine: structuredClone(row.spec.machine),
          commit: { operation: { kind: "action", action: "construct.parts", params: { parts: { kind: "const", value: [{ origin: [0, 0, 0], extent: [1, 1, 1] }] }, typology: { kind: "const", value: "building.building.wall" }, attributes: { kind: "const", value: {} } } } },
        })!;
        const document = { model: new Model(), nodes: [] };
        const runtime = createInteractionRuntime(spec, { kernel: M as unknown as SpatialKernel, previewKernel: M, mode: "fast", document, history: new DocumentHistory() });
        const revision = (): number => (runtime.getSnapshot().display.items.find((item) => item.kind === "pointer-axis")?.params?.revision as number | undefined) ?? 0;
        const published = [revision()];
        for (const step of row.steps) {
          await runtime.send({ kind: step.event, point: step.point, ...(step.seen === undefined ? {} : { revision: published[step.seen] }) });
          published.push(revision());
          expect(runtime.getSnapshot().state).toBe(step.expect.state);
          expect(runtime.getSnapshot().context.height ?? null).toBe(step.expect.height);
        }
      });
    }
  });

  describe("presented model definitions", () => {
    it("offers the tools and typologies of every definition a pane presents", () => {
      const presented = listModelDefinitionManifests().filter((row) => row.presentedBy !== undefined);
      expect(presented.length).toBeGreaterThan(0);
      for (const row of presented) {
        const pane = row.presentedBy!;
        expect(presentedModelDefinitionIds(pane)).toContain(row.id);
        const offered = new Set(listSpatialInteractionsForModelDefinition(pane).map((entry) => entry.id));
        for (const entry of listSpatialInteractionsForModelDefinition(row.id)) {
          expect(offered.has(entry.id), `${pane}: ${entry.id}`).toBe(true);
          expect(() => assertActionAvailableInModelDefinition(loadSpatialInteraction(entry.id)!.commit.operation.action, pane)).not.toThrow();
        }
      }
    });
  });

  describe("pointer axis", () => {
    const spec = { machine: { states: [{ name: "height", pointerAxis: { origin: { kind: "const", value: [1, 2, 0] }, direction: { kind: "const", value: [0, 0, 2] } } }] } } as unknown as InteractionSpec;

    it("has a unit direction and levels a snap point as three projects it", () => {
      const drag = statePointerAxis(spec, "height", { context: {}, preview: M })!;
      expect(drag).toEqual({ origin: [1, 2, 0], axis: [0, 0, 1] });
      const line = new THREE.Line3(new THREE.Vector3(1, 2, 0), new THREE.Vector3(1, 2, 1));
      near(alongAxis([5, -4, 2.5], drag), line.closestPointToPoint(new THREE.Vector3(5, -4, 2.5), false, new THREE.Vector3()).toArray());
    });

    it("names each axis with a positive revision that changes with the axis", () => {
      const drag = statePointerAxis(spec, "height", { context: {}, preview: M })!;
      expect(pointerAxisRevision(drag)).toBe(pointerAxisRevision({ ...drag }));
      expect(pointerAxisRevision(drag)).toBeGreaterThan(0);
      expect(pointerAxisRevision({ ...drag, origin: [1, 3, 0] })).not.toBe(pointerAxisRevision(drag));
      expect(pointerAxisRevision(null)).toBe(0);
    });

    it("has none in a state that declares none", () => {
      expect(statePointerAxis(spec, "other", { context: {}, preview: M })).toBeNull();
    });
  });

  describe("definition names", () => {
    it("refuses numbered duplicates and names over 28 characters", () => {
      expect(brokenDefinitionNames(new Set(["width", "width2", "edge1", "edge2", "point3", "a".repeat(29), "b".repeat(28)]))).toEqual(["width2", "edge2", "a".repeat(29)]);
    });
  });

  describe("shipped interaction assets", () => {
    const root = fileURLToPath(new URL(ASSETS, import.meta.url));
    const files = existsSync(root) ? (readdirSync(root, { recursive: true }) as string[]).filter((file) => file.includes("🕹️interactions") && file.endsWith(".json")).sort() : [];

    it("parses every one", () => {
      expect(files.length).toBeGreaterThan(0);
      const refused = files.filter((file) => parseInteractionSpec(JSON.parse(readFileSync(`${root}/${file}`, "utf8"))) === null);
      expect(refused).toEqual([]);
    });
  });

  describe("round parts", () => {
    const round = { origin: [1, 2, 0.5], extent: [0.6, 0.6, 3], yaw: 0.8, shape: "cylinder" };
    const centre = new THREE.Vector3(0.3, 0.3, 0).applyMatrix4(new THREE.Matrix4().makeRotationZ(round.yaw).setPosition(1, 2, 0.5));
    const solidBounds = (model: Model, object: Row): THREE.Box3 => {
      const box = new THREE.Box3();
      for (const solid of Object.values(object.primitives as Row)) {
        const found = M.modelObjectAabb(model, model.solids[solid as string as keyof Model["solids"]]!)!;
        box.expandByPoint(new THREE.Vector3(...found.min)).expandByPoint(new THREE.Vector3(...found.max));
      }
      return box;
    };
    const solidVolume = (model: Model, object: Row): number =>
      Object.values(object.primitives as Row).reduce((sum: number, id) => {
        const primitive = model.solids[id as string as keyof Model["solids"]]!.solid;
        if (primitive?.kind === "cylinder") return sum + Math.PI * primitive.radius ** 2 * primitive.height;
        const points = [...solidVertices(model, id as string).values()].map((v) => new THREE.Vector3(...v));
        let six = 0;
        for (const face of new ConvexHull().setFromPoints(points).faces) {
          const [a, b, c] = [face.edge.prev.head(), face.edge.head(), face.edge.next.head()].map((vertex) => vertex.point.clone().sub(points[0]!));
          six += a!.dot(b!.cross(c!));
        }
        return sum + Math.abs(six) / 6;
      }, 0);
    const previewBounds = (part: BoxPart): THREE.Box3 => {
      if (part.shape !== "cylinder") return new THREE.Box3().setFromPoints(boxPartCorners(part).map((c) => new THREE.Vector3(...c)));
      const axis = roundPartAxis(part);
      const solid = new THREE.CylinderGeometry(axis.radius, axis.radius, axis.height, 720).rotateX(Math.PI / 2).translate(axis.base[0], axis.base[1], axis.base[2] + axis.height / 2);
      solid.computeBoundingBox();
      return solid.boundingBox!;
    };
    const boundsNear = (actual: THREE.Box3, expected: THREE.Box3) => {
      expect(actual.min.distanceTo(expected.min)).toBeLessThanOrEqual(1e-4);
      expect(actual.max.distanceTo(expected.max)).toBeLessThanOrEqual(1e-4);
    };
    const commit = (parts: readonly Row[], typology = "building.building.column") => {
      const model = new Model();
      const built = construct("construct.parts", { parts, typology }, model, M);
      applyModelDiff(model, built.diff);
      applyObjectChanges(model, built.objects, "after");
      return { model, ids: built.objects.map((change) => change.after!.id as string) };
    };

    it("reads the round form and refuses what has no true circle", () => {
      expect(parseBoxParts([round])![0]!.shape).toBe("cylinder");
      for (const shape of [undefined, null, "box"]) expect(parseBoxParts([{ ...round, shape }])![0]).not.toHaveProperty("shape");
      for (const bad of [{ extent: [0.6, 0.5, 3] }, { extent: [0, 0, 3] }, { rise: 0.2 }, { mitre: [0.1, 0] }, { shape: "prism" }]) expect(parseBoxParts([{ ...round, ...bad }]), JSON.stringify(bad)).toBeNull();
    });

    it("has the volume and the centre three computes", () => {
      const part = parseBoxParts([round])![0]!;
      expect(boxPartVolume(part)).toBeCloseTo(Math.PI * 0.3 ** 2 * 3, 12);
      const axis = roundPartAxis(part);
      expect(new THREE.Vector3(...axis.base).distanceTo(centre)).toBeLessThanOrEqual(1e-12);
      expect([axis.radius, axis.height]).toEqual([0.3, 3]);
    });

    it("previews a round part as a closed cylinder facing outward, a box part as its prism", () => {
      for (const part of [round, { ...round, shape: null }]) {
        const parsed = parseBoxParts([part])![0]!;
        const position = partGeometry(parsed).getAttribute("position");
        const points = Array.from({ length: position.count }, (_, i) => new THREE.Vector3().fromBufferAttribute(position as unknown as THREE.BufferAttribute, i));
        boundsNear(new THREE.Box3().setFromPoints(points), previewBounds(parsed));
        let six = 0;
        for (let i = 0; i < points.length; i += 3) six += points[i]!.clone().sub(points[0]!).dot(points[i + 1]!.clone().sub(points[0]!).cross(points[i + 2]!.clone().sub(points[0]!)));
        expect(Math.abs(six / 6 / boxPartVolume(parsed) - 1)).toBeLessThanOrEqual(2e-3);
      }
    });

    it("commits an exact cylinder whatever the typology", () => {
      for (const typology of ["building.building.column", "building.building.wall"]) {
        const { model, ids } = commit([round], typology);
        const object = model.objects[ids[0]! as keyof Model["objects"]]!;
        const [solid] = Object.values(object.primitives as Row);
        const primitive = model.solids[solid as keyof Model["solids"]]!.solid as Row;
        expect(primitive.kind).toBe("cylinder");
        near(primitive, { base: centre.toArray(), axis: [0, 0, 1], radius: 0.3, height: 3 });
        boundsNear(solidBounds(model, object), previewBounds(parseBoxParts([round])![0]!));
        expect(object.attributes).not.toHaveProperty("hostFrame");
      }
    });

    it("commits an exact prism for a column part without a shape", () => {
      const { model, ids } = commit([{ ...round, shape: null }]);
      const object = model.objects[ids[0]! as keyof Model["objects"]]!;
      expect(solidVolume(model, object)).toBeCloseTo(0.6 * 0.6 * 3, 9);
    });

    it("hosts to its circle or its axis and snaps to its centres", () => {
      const { model, ids } = commit([round]);
      const index = buildSceneIndex(sceneElements(model), null);
      const beside = centre.clone().add(new THREE.Vector3(0.5, 0, 0)).toArray() as Vec3;
      const hit = index.host(beside, ["building.building.column"], 0.21, true)!;
      near(hit, { id: ids[0], start: centre.toArray(), end: centre.toArray(), thickness: 0.6, height: 3, base: 0.5, parameter: 0, point: centre.toArray(), openings: [] });
      expect(index.host(beside, ["building.building.column"], 0.19, true)).toBeNull();
      expect(index.host(beside, ["building.building.column"], 0.49)).toBeNull();
      expect(index.host(beside, ["building.building.column"], 0.51)!.id).toBe(ids[0]);
      for (const [rise, z] of [[0, 0.5], [3, 3.5]] as const) near(index.snap([centre.x + 0.02, centre.y, z], 0.1), { point: [centre.x, centre.y, 0.5 + rise], kind: "center", id: ids[0] });
      expect(index.snap([1, 2, 0.5], 0.05).kind).toBe("none");
      expect(() => construct("construct.hosted", { hostId: ids[0], openings: [{ origin: [1, 2, 1], extent: [0.2, 0.2, 0.2], yaw: 0.8 }] }, model, M)).toThrow(CommitRefusal);
    });

    it("refuses a round opening", () => {
      const { model, ids } = commit([{ origin: [0, 0, 0], extent: [4, 0.6, 3], yaw: 0 }], "building.building.wall");
      expect(() => construct("construct.hosted", { hostId: ids[0], openings: [{ origin: [1, 0, 1], extent: [0.6, 0.6, 1], yaw: 0, shape: "cylinder" }] }, model, M)).toThrow(CommitRefusal);
    });

    it("previews every committed part with the same bounds and volume", () => {
      const cases: { readonly name: string; readonly model: Model; readonly params: Row; readonly action: ConstructAction; readonly produced?: string }[] = [];
      for (const row of read("🧱️commits").cases) {
        if (!row.expect.accepted) continue;
        const pass = env(structuredClone(row.context ?? {}));
        const params = Object.fromEntries(Object.entries(row.operation.params as Record<string, Expr>).map(([key, expr]) => [key, evalExpr(expr, pass)]));
        cases.push({ name: row.name, model: modelOf(row.scene.objects), params, action: row.operation.action as ConstructAction, produced: row.produces });
      }
      for (const row of read("📐️mitred-parts").cases) {
        const parts = row.parts ?? (row.part ? [row.part] : null);
        if (parts && parseBoxParts(parts)) cases.push({ name: row.name, model: new Model(), params: { parts, typology: "t" }, action: "construct.parts" });
      }
      cases.push({ name: "round parts of two sizes", model: new Model(), params: { parts: [round, { ...round, origin: [5, 0, 0], extent: [1.2, 1.2, 0.4], yaw: -2 }], typology: "t" }, action: "construct.parts" });
      let compared = 0;
      for (const row of cases) {
        const built = construct(row.action, row.params, row.model, M, row.produced);
        const previewed = (row.params.parts ? parseBoxParts(row.params.parts, typeof row.params.height === "number" ? row.params.height : undefined) : null) ?? [];
        applyModelDiff(row.model, built.diff);
        applyObjectChanges(row.model, built.objects, "after");
        const created = built.objects.filter((change) => !change.before).map((change) => change.after!);
        expect(created.length, row.name).toBe(previewed.length);
        previewed.forEach((part, i) => {
          boundsNear(solidBounds(row.model, created[i]!), previewBounds(part));
          expect(Math.abs(solidVolume(row.model, created[i]!) - boxPartVolume(part)), row.name).toBeLessThanOrEqual(1e-6);
          compared += 1;
        });
      }
      expect(compared).toBeGreaterThan(20);
    });
  });

  describe("spline samples", () => {
    const call = (name: string, ...args: unknown[]) => evalExpr({ kind: "call", function: name, args: args.map((value) => ({ kind: "const", value })) } as Expr, env()) as Vec3[] | null;
    const control: Vec3[] = [[0, 0, 0], [1, 2, 0], [3, 3, 1], [4, 0, 0], [6, 1, 2], [7, 4, 0]];
    const nurbs = (knots: number[], controls: readonly Vec3[], degree: number) => new NURBSCurve(degree, knots, controls.map((p) => new THREE.Vector4(p[0], p[1], p[2], 1)), degree, knots.length - degree - 1);
    const matches = (samples: readonly Vec3[], curve: NURBSCurve) => samples.forEach((point, i) => expect(curve.getPoint(i / (samples.length - 1)).distanceTo(new THREE.Vector3(...point)), String(i)).toBeLessThanOrEqual(1e-9));

    it("samples the clamped uniform B-spline three evaluates", () => {
      for (const degree of [1, 2, 3, 5]) {
        const interior = control.length - degree - 1;
        const knots = [...Array<number>(degree + 1).fill(0), ...Array.from({ length: interior }, (_, i) => (i + 1) / (interior + 1)), ...Array<number>(degree + 1).fill(1)];
        matches(call("bsplinePoints", control, degree, false, 33)!, nurbs(knots, control, degree));
      }
    });

    it("samples the periodic B-spline three evaluates and returns to the start", () => {
      const knots = Array.from({ length: control.length + 7 }, (_, i) => i - 3);
      const samples = call("bsplinePoints", control, 3, true, 41)!;
      matches(samples, nurbs(knots, [...control, ...control.slice(0, 3)], 3));
      expect(samples[40]).toEqual(samples[0]);
    });

    it("passes through every interpolated point", () => {
      const open: Vec3[] = [[0, 0, 0], [2, 0, 0], [2, 2, 0], [4, 2, 0], [4, 4, 0]];
      const square: Vec3[] = [[0, 0, 0], [2, 0, 0], [2, 2, 0], [0, 2, 0]];
      for (const [points, closed, spans] of [[open, false, 4], [square, true, 4], [open.slice(0, 2), false, 1], [open.slice(0, 3), false, 2]] as const) {
        const samples = call("interpolatedPoints", points, closed, spans * 8 + 1)!;
        points.forEach((point, i) => expect(new THREE.Vector3(...samples[i * 8]!).distanceTo(new THREE.Vector3(...point))).toBeLessThanOrEqual(1e-9));
        if (closed) expect(samples.at(-1)).toEqual(samples[0]);
      }
    });

    it("measures and draws a committed curve as these samples", () => {
      for (const through of [false, true]) {
        const curve = M.nurbsCurveFromPoles(control, through)!;
        const ends = [control[0]!, control.at(-1)!];
        const vertices = Object.fromEntries(ends.map((position, i) => [`v${i}`, { id: `v${i}`, position }])) as unknown as Parameters<typeof M.edgeSamplePoints>[0];
        const drawn = M.edgeSamplePoints(vertices, { id: "e", vertexIds: ["v0", "v1"], curve } as unknown as Parameters<typeof M.edgeSamplePoints>[1]);
        const expected = through ? call("interpolatedPoints", control, false, drawn.length)! : call("bsplinePoints", control, 3, false, drawn.length)!;
        near(drawn, expected);
        const exact = through ? call("interpolatedPoints", control, false, 256)! : call("bsplinePoints", control, 3, false, 256)!;
        const length = exact.reduce((sum, point, i) => (i === 0 ? 0 : sum + new THREE.Vector3(...point).distanceTo(new THREE.Vector3(...exact[i - 1]!))), 0);
        expect(Math.abs(M.edgeCurveLength(curve, ends) - length)).toBeLessThanOrEqual(1e-3 * length);
      }
    });

    it("is null for what no commit would build", () => {
      for (const args of [[control.slice(0, 3), 3, false, 8], [control, 0, false, 8], [control, 6, false, 8], [control, 2.5, false, 8], [control, 3, false, 1], [control, 3, false, 257], [control.slice(0, 2), 1, true, 8], [[...control, [0, null, 0]], 3, false, 8], [null, 3, false, 8]])
        expect(call("bsplinePoints", ...args), JSON.stringify(args)).toBeNull();
      for (const args of [[control.slice(0, 1), false, 8], [control.slice(0, 2), true, 8], [[[0, 0, 0], [0, 0, 0], [1, 0, 0]], false, 8], [[[0, 0, 0], [1, 0, 0], [0, 0, 0]], true, 8], [control, false, 300]]) expect(call("interpolatedPoints", ...args), JSON.stringify(args)).toBeNull();
    });
  });
}
