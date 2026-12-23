import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import type { Vec3 } from "@semio-tech/framework/3d";
import { Model } from "@semio-tech/s-spatial-kernel-ts/geometry/model";
import type { SpatialKernel } from "@semio-tech/s-spatial-kernel-ts/spatial";
import { constructColumn, constructLinearPrism, constructPrismFromCurve } from "../../🟦️.ts";

type Fixture = {
  readonly cases: ReadonlyArray<{ id: string; pointA: Vec3; pointB: Vec3; thickness: number; height: number; volume: number }>;
  readonly refusals: ReadonlyArray<{ pointA: Vec3; pointB: Vec3; thickness?: number; height?: number }>;
};

const fixture = JSON.parse(readFileSync(new URL("../🧫️fixtures/🧱️linear-prism/🔣️.json", import.meta.url), "utf8")) as Fixture;

type Extrusion = { wireId: string; distance: number; direction: Vec3; model: Model };

function recordingKernel() {
  const polylines: Vec3[][] = [];
  const extrusions: Extrusion[] = [];
  const kernel = {
    async executeCommandDiff(commandId: string, params: Record<string, unknown>) {
      expect(commandId).toBe("curve.polyline");
      polylines.push(params.points as Vec3[]);
      return { diff: { wires: { added: [{ id: `wire-${polylines.length}`, edgeIds: [] }] } } };
    },
    async extrudeWireDiff(input: Extrusion) {
      extrusions.push(input);
      return { diff: {}, solid: "solid-1" };
    },
  };
  return { kernel: kernel as unknown as SpatialKernel, polylines, extrusions };
}

function shoelaceArea(ring: readonly Vec3[]): number {
  let twice = 0;
  for (let index = 0; index < ring.length - 1; index += 1) twice += ring[index]![0] * ring[index + 1]![1] - ring[index + 1]![0] * ring[index]![1];
  return Math.abs(twice) / 2;
}

describe("constructLinearPrism", () => {
  it.each(fixture.cases)("extrudes the $id footprint to the fixture volume", async (row) => {
    const { kernel, polylines, extrusions } = recordingKernel();
    await constructLinearPrism(kernel, { pointA: row.pointA, pointB: row.pointB, thickness: row.thickness, height: row.height });
    expect(polylines).toHaveLength(1);
    expect(extrusions).toHaveLength(1);
    expect(extrusions[0]!.direction).toEqual([0, 0, 1]);
    expect(extrusions[0]!.distance).toBe(row.height);
    expect(shoelaceArea(polylines[0]!) * extrusions[0]!.distance).toBeCloseTo(row.volume, 9);
    const ring = polylines[0]!;
    expect(ring[0]).toEqual(ring[ring.length - 1]);
    expect(ring.every((point) => point[2] === row.pointA[2])).toBe(true);
  });

  it.each(fixture.refusals)("refuses degenerate input %j", async (row) => {
    const { kernel, extrusions } = recordingKernel();
    await expect(constructLinearPrism(kernel, row)).rejects.toThrow();
    expect(extrusions).toHaveLength(0);
  });
});

describe("constructPrismFromCurve", () => {
  it("extrudes the caller's wire upward by the requested height inside the caller's model", async () => {
    const { kernel, extrusions } = recordingKernel();
    const model = new Model();
    await constructPrismFromCurve(kernel, { model, wireId: "wire-9", height: 4.5 });
    expect(extrusions).toHaveLength(1);
    expect(extrusions[0]).toEqual({ wireId: "wire-9", distance: 4.5, direction: [0, 0, 1], model });
    expect(extrusions[0]!.model).toBe(model);
  });

  it("defaults the height to 2.7", async () => {
    const { kernel, extrusions } = recordingKernel();
    await constructPrismFromCurve(kernel, { model: new Model(), wireId: "wire-1" });
    expect(extrusions[0]!.distance).toBe(2.7);
  });

  it.each([[{ wireId: "w" }], [{ model: new Model() }], [{ model: new Model(), wireId: "" }], [{ model: {}, wireId: "w" }], [{ model: new Model(), wireId: "w", height: -2 }]])("refuses %j", async (params) => {
    const { kernel, extrusions } = recordingKernel();
    await expect(constructPrismFromCurve(kernel, params)).rejects.toThrow();
    expect(extrusions).toHaveLength(0);
  });
});
