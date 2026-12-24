/** 🤏️ Press, drag and release in TypeScript against the shared fixture, with `three` as the third-party reference for the drag threshold and the snap. */
import { readdirSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import * as THREE from "three";
import { parseInteractionSpec, type InteractionSpec } from "@semio-tech/s-spatial-kernel-ts/geometry/interaction-spec";
import { Model } from "@semio-tech/s-spatial-kernel-ts/geometry/model";
import { preciseSpatialKernelMath } from "@semio-tech/s-spatial-kernel-ts/preview";
import { applyModelDiff, type SpatialKernel } from "@semio-tech/s-spatial-kernel-ts/spatial";
import { createInteractionRuntime } from "../../../🗿️artifact/🏃️interaction-runtime/🟦️.ts";
import { applyObjectChanges } from "../../../🗿️artifact/📨️interaction-model/🟦️.ts";
import { isDrag, pointerPayload, type Pointer } from "../../🎰️interaction-state/🤏️pointer/🟦️.ts";
import { setSceneGrid } from "../../🎰️interaction-state/🧲️scene-index/🟦️.ts";
import type { ActionsTestDependencies } from "../../🎒️test-dependencies/🟦️.ts";
import type { Vec3 } from "@semio-tech/framework/3d";

const FIXTURE = "../../../../../../../../../🎬️interaction-spec/🧪️tests/🧫️fixtures/🤏️drags/🔣️.json";
const ASSETS = "../../../../../📚️examples/🖼️assets/🏗️modelDefinitions/";

type Row = Record<string, any>;

export async function registerDragTests(vitest: NonNullable<ImportMeta["vitest"]>, dependencies: ActionsTestDependencies): Promise<void> {
  dependencies.__actionsTestRuntime!.bootstrapCadModules();
  const { BrepjsKernel } = await import("@semio-tech/cad-js/testing/spatial-kernel/brepjs");
  const { describe, expect, it } = vitest;
  const fixture = JSON.parse(readFileSync(fileURLToPath(new URL(FIXTURE, import.meta.url)), "utf8")) as { dragPixels: number; drags: Row[]; clicks: Row[]; snaps: { wire: Vec3[]; rows: Row[] } };
  const root = fileURLToPath(new URL(ASSETS, import.meta.url));
  const specs = new Map<string, InteractionSpec>(
    (readdirSync(root, { recursive: true }) as string[])
      .filter((file) => file.includes("🕹️interactions") && file.endsWith(".json"))
      .map((file) => parseInteractionSpec(JSON.parse(readFileSync(`${root}/${file}`, "utf8")))!)
      .map((spec) => [spec.id, spec]),
  );
  class DragKernel extends BrepjsKernel {
    override async executeCommandDiff() {
      return { diff: { vertices: { added: [{ id: "drag-result" as never, position: [0, 0, 0] as Vec3 }] } } };
    }
  }
  const kernel = new DragKernel() as unknown as SpatialKernel;
  const pointer = (row: Row, key: string): Pointer => ({ point: row[key] as Vec3, unitsPerPixel: row.unitsPerPixel, shift: row.shift, ctrl: row.ctrl, alt: row.alt, meta: row.meta });
  const begun = async (interaction: string, prelude: readonly string[] = [], model: Model = new Model()) => {
    setSceneGrid(model, null);
    const runtime = createInteractionRuntime(specs.get(interaction)!, { kernel, previewKernel: preciseSpatialKernelMath, mode: "fast", document: { model, nodes: [] } });
    for (const kind of ["start", ...prelude]) await runtime.send({ kind });
    return runtime;
  };
  const wired = (points: readonly Vec3[]): Model => {
    const model = new Model();
    const vertices = points.map((position, i) => ({ id: `w-v${i}`, position }));
    const edges = vertices.slice(1).map((vertex, i) => ({ id: `w-e${i}`, vertexIds: [vertices[i]!.id, vertex.id] }));
    applyModelDiff(model, { vertices: { added: vertices }, edges: { added: edges }, wires: { added: [{ id: "w", edgeIds: edges.map((edge) => edge.id) }] } } as unknown as Parameters<typeof applyModelDiff>[1]);
    applyObjectChanges(model, [{ id: "w", before: null, after: { id: "w", typology: "curve.line", primitives: { wire: "w" }, attributes: {} } as never }], "after");
    return model;
  };

  describe("press, drag and release", () => {
    for (const row of fixture.drags) {
      it(row.name, async () => {
        const [from, to] = [pointer(row, "from"), pointer(row, "to")];
        const dragged = await begun(row.interaction, row.prelude);
        const clicked = await begun(row.interaction, row.prelude);
        const move = (runtime: typeof dragged) => runtime.send({ kind: "pointer.move", ...pointerPayload(to) });
        expect(dragged.takesRelease()).toBe(true);
        await dragged.press(from);
        await move(dragged);
        expect(await dragged.release(to)).toBe(true);
        for (const point of [from, to]) {
          await clicked.press(point);
          await clicked.release(point);
          await move(clicked);
        }
        await move(dragged);
        const [one, two] = [dragged.getSnapshot(), clicked.getSnapshot()];
        expect(one.state).toBe(row.state);
        expect({ state: one.state, context: one.context }).toEqual({ state: two.state, context: two.context });
      });
    }

    for (const row of fixture.clicks) {
      it(row.name, async () => {
        const runtime = await begun(row.interaction, row.prelude);
        if (row.from) await runtime.press(pointer(row, "from"));
        await runtime.release(pointer(row, "to"));
        expect(runtime.getSnapshot().state).toBe(row.state);
      });
    }

    for (const row of fixture.snaps.rows) {
      it(`snap: ${row.name}`, async () => {
        const runtime = await begun("curve.line", [], wired(fixture.snaps.wire));
        await runtime.send({ kind: "pointer.move", ...pointerPayload(pointer(row, "point")) });
        expect(runtime.getSnapshot().context.snap).toMatchObject(row.expect);
      });
    }

    it("agrees with three on the drag threshold and on the point a snap reaches", () => {
      for (const row of [...fixture.drags, ...fixture.clicks.filter((entry) => entry.from)]) {
        const way = new THREE.Vector3(...(row.from as Vec3)).distanceTo(new THREE.Vector3(...(row.to as Vec3)));
        expect(isDrag(row.from, row.to, row.unitsPerPixel), row.name).toBe(way > fixture.dragPixels * row.unitsPerPixel);
      }
      for (const row of fixture.snaps.rows.filter((entry) => entry.expect.kind === "endpoint")) {
        const at = new THREE.Vector3(...(row.point as Vec3));
        const nearest = fixture.snaps.wire.map((end) => new THREE.Vector3(...end)).sort((a, b) => a.distanceTo(at) - b.distanceTo(at))[0]!;
        expect(nearest.toArray(), row.name).toEqual(row.expect.point);
      }
    });
  });
}
