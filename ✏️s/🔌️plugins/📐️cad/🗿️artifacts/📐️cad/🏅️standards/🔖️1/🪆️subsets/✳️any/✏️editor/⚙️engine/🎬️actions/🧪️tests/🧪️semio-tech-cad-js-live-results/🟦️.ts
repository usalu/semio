/** 🔮️ The live result in TypeScript: the path root and the display item of a parsed tool, the parameters of the computed commits against the shared table, with `three` boxes as the third-party reference for its boolean volumes. */
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import * as THREE from "three";
import { evalExpr } from "@semio-tech/s-spatial-kernel-ts/geometry/expressions";
import { parseInteractionSpec } from "@semio-tech/s-spatial-kernel-ts/geometry/interaction-spec";
import { Model } from "@semio-tech/s-spatial-kernel-ts/geometry/model";
import { preciseSpatialKernelMath } from "@semio-tech/s-spatial-kernel-ts/preview";
import type { SpatialKernel } from "@semio-tech/s-spatial-kernel-ts/spatial";
import { resolveCommitParams } from "../../../🗿️artifact/🏃️interaction-runtime/🎚️commit-params/🟦️.ts";
import { editDiff, isEditAction } from "../../../🗿️artifact/🏃️interaction-runtime/🔀️edits/🟦️.ts";
import type { LiveResult } from "../../🖼️display-model/🟦️.ts";
import type { ActionsTestDependencies } from "../../🎒️test-dependencies/🟦️.ts";

const TABLE = "../../../../../../../../../🎬️interaction-spec/🧪️tests/🧫️fixtures/🔮️results/🔣️.json";

type Row = Record<string, any>;

const path = (root: string, ...names: string[]): Row => ({ kind: "path", root, segments: names.map((name) => ({ kind: "field", name })) });
const label = { native: { en: "Volume", de: "Volumen" }, reuse: { en: "Volume", de: "Volumen" } };

const SPEC = {
  schema: "spatial.interaction",
  id: "test.result",
  version: "1.0.0",
  machine: { initial: "open", states: [{ name: "open", on: [{ event: "confirm", transitions: [{ target: "done", guard: "ready" }] }] }, { name: "done", final: true }] },
  guards: [{ name: "ready", expr: { kind: "exists", target: { root: "result", segments: [{ kind: "field", name: "volume" }] } } }],
  display: {
    states: [
      {
        state: "open",
        items: [
          { kind: "result", id: "result", role: "result" },
          { kind: "readout", id: "rows", rows: [{ id: "status", label, value: path("result", "status"), quantity: "plain" }, { id: "volume", label, value: path("result", "volume"), quantity: "volume" }, { id: "reason", label, value: path("result", "reason"), quantity: "plain" }] },
        ],
      },
    ],
  },
  commit: { operation: { kind: "action", action: "solid.union", params: { targets: path("context", "targets") } } },
};

export async function registerLiveResultTests(vitest: NonNullable<ImportMeta["vitest"]>, dependencies: ActionsTestDependencies): Promise<void> {
  const { resolveDisplay } = dependencies;
  const { describe, expect, it } = vitest;
  const table = JSON.parse(readFileSync(fileURLToPath(new URL(TABLE, import.meta.url)), "utf8")) as { scene: Record<string, Row>; cases: Row[] };
  const LINES = [[[0, 0, 0], [1, 0, 0]]] as const;

  describe("live results", () => {
    const spec = parseInteractionSpec(SPEC)!;
    const shown = (result?: LiveResult) => resolveDisplay(spec, "open", {}, preciseSpatialKernelMath, undefined, result).items;
    const outline = (result?: LiveResult) => shown(result).find((item) => item.kind === "result");
    const rows = (result?: LiveResult) => Object.fromEntries(((shown(result).find((item) => item.kind === "readout")?.params?.rows ?? []) as Row[]).map((row) => [row.id, row.value]));

    it("computes until it is told otherwise and draws nothing without a shape", () => {
      expect(outline()).toBeUndefined();
      expect(rows()).toEqual({ status: "computing" });
    });

    it("draws the built edges, in warning while a newer result computes, nothing once refused", () => {
      expect(outline({ value: { status: "ready", volume: 15 }, lines: LINES })?.params).toEqual({ lines: LINES });
      expect(outline({ value: { status: "computing", progress: 0.5 }, lines: LINES })?.params).toEqual({ lines: LINES, tone: "warning" });
      expect(outline({ value: { status: "refused" }, lines: LINES })).toBeUndefined();
    });

    it("shows the measures and the reason of the root", () => {
      expect(rows({ value: { status: "ready", volume: 15 } })).toEqual({ status: "ready", volume: 15 });
      const reason = { en: "the operation produced an empty shape", de: "die Operation ergab eine leere Form" };
      expect(rows({ value: { status: "refused", reason } })).toEqual({ status: "refused", reason });
    });

    it("gives the root to the display alone", () => {
      const path = { kind: "path", root: "result", segments: [{ kind: "field", name: "volume" }] } as const;
      expect(evalExpr(path, { context: { volume: 1 } })).toBeUndefined();
      expect(evalExpr(path, { context: {}, result: { volume: 15 } })).toBe(15);
    });

    const idOf = (value: unknown): string => (typeof value === "string" ? value : (value as { object: string }).object);
    const params = (row: Row): Row => Object.fromEntries(Object.entries(row.params as Row).map(([name, value]) => [name, Array.isArray(value) ? value.map(idOf) : value]));

    for (const row of table.cases) {
      it(`takes the parameters of the table: ${row.name}`, () => {
        const { refused } = resolveCommitParams(row.action, params(row));
        expect(refused).toEqual(row.expect.refused === "union-needs-two" ? ["targets"] : []);
      });
    }

    const box = (name: string): THREE.Box3 => {
      const { origin, extent } = table.scene[name]!;
      return new THREE.Box3(new THREE.Vector3(...origin), new THREE.Vector3(...origin).add(new THREE.Vector3(...extent)));
    };
    const volume = (solid: THREE.Box3): number => {
      if (solid.isEmpty()) return 0;
      const size = solid.getSize(new THREE.Vector3());
      return size.x * size.y * size.z;
    };
    const pairs = table.cases.filter((row) => row.action.startsWith("solid.") && row.expect.volume !== undefined && Object.values(row.params as Record<string, string[]>).flat().length === 2 && Object.values(row.params as Record<string, string[]>).flat().every((name) => table.scene[name]!.kind === "box"));

    it("has box pairs to compare", () => expect(pairs.length).toBeGreaterThanOrEqual(5));

    for (const row of pairs) {
      it(`has the volume three's boxes give: ${row.name}`, () => {
        const [a, b] = Object.values(row.params as Record<string, string[]>).flat().map(box) as [THREE.Box3, THREE.Box3];
        const shared = volume(a.clone().intersect(b));
        const expected = row.action === "solid.union" ? volume(a) + volume(b) - shared : row.action === "solid.intersection" ? shared : volume(a) - shared;
        expect(row.expect.volume).toBeCloseTo(expected, 9);
      });
    }

    it("hands every computed edit to the kernel under its operand names", async () => {
      const sent: [string, readonly string[]][] = [];
      const kernel = { executeCommandDiff: async (command: string, operands: Row) => (sent.push([command, Object.keys(operands).filter((name) => name !== "model")]), { diff: {} }) } as unknown as SpatialKernel;
      for (const name of ["union: two overlapping boxes", "intersection: overlapping boxes", "difference: corner notch", "split: box at its middle", "trim: box by a plane"]) {
        const row = table.cases.find((entry) => entry.name === name)!;
        expect(isEditAction(row.action)).toBe(true);
        await editDiff(row.action, params(row), new Model(), kernel);
      }
      expect(sent).toEqual([
        ["solid.booleanUnion", ["targets"]],
        ["solid.booleanIntersection", ["firstSet", "secondSet"]],
        ["solid.booleanDifference", ["baseObjects", "cutterObjects"]],
        ["edit.split", ["splitObjects", "cutters"]],
        ["edit.trim", ["trimmedObjects", "cutters"]],
      ]);
    });
  });
}
