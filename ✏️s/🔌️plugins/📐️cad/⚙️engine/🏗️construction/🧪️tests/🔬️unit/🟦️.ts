import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import type { Vec3 } from "@semio-tech/framework/3d";
import { Model } from "@semio-tech/s-spatial-kernel-ts/geometry/model";
import type { SpatialKernel } from "@semio-tech/s-spatial-kernel-ts/spatial";
import { constructBoxFromPoints, constructLinearPrism, constructPrismFromCurve } from "../../🟦️.ts";

type Fixture = {
  readonly cases: ReadonlyArray<{ id: string; pointA: Vec3; pointB: Vec3; thickness: number; height: number; volume: number }>;
  readonly refusals: ReadonlyArray<{ pointA: Vec3; pointB: Vec3; thickness?: number; height?: number }>;
};

const fixture = JSON.parse(readFileSync(new URL("../🧫️fixtures/🧱️linear-prism/🔣️.json", import.meta.url), "utf8")) as Fixture;

type Extrusion = { wireId: string; distance: number; direction: Vec3; model: Model };
type Box = { cornerA: Vec3; cornerB: Vec3; height: number };

function recordingKernel() {
  const polylines: Vec3[][] = [];
  const extrusions: Extrusion[] = [];
  const boxes: Box[] = [];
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
    async createBoxFromCornersDiff(input: Box) {
      boxes.push(input);
      return { diff: {}, solid: "solid-1" };
    },
  };
  return { kernel: kernel as unknown as SpatialKernel, polylines, extrusions, boxes };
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

describe("constructBoxFromPoints", () => {
  it("spans the diagonal plan points at the lowest elevation with the requested height", async () => {
    const { kernel, boxes } = recordingKernel();
    await constructBoxFromPoints(kernel, { pointA: [4, 1, 2], pointB: [1, 3, 5], thickness: 0.5, height: 3 });
    expect(boxes).toEqual([{ cornerA: [1, 1, 2], cornerB: [4, 3, 2], height: 3 }]);
  });

  it("applies the thickness on a zero-length plan axis only", async () => {
    const { kernel, boxes } = recordingKernel();
    await constructBoxFromPoints(kernel, { pointA: [2, 0, 0], pointB: [2, 4, 0], thickness: 0.25, height: 2 });
    expect(boxes).toEqual([{ cornerA: [2, 0, 0], cornerB: [2.25, 4, 0], height: 2 }]);
  });

  it("defaults thickness to 0.2 and height to 2.7", async () => {
    const { kernel, boxes } = recordingKernel();
    await constructBoxFromPoints(kernel, { pointA: [0, 0, 0], pointB: [0, 0, 0] });
    expect(boxes).toEqual([{ cornerA: [0, 0, 0], cornerB: [0.2, 0.2, 0], height: 2.7 }]);
  });

  it.each([[{ pointA: [0, 0], pointB: [1, 1, 0] }], [{ pointA: [0, 0, 0], pointB: [1, 1, 0], height: 0 }], [{ pointA: [0, 0, 0], pointB: [1, 1, Number.NaN] }], [{ pointA: [0, 0, 0], pointB: [1, 1, 0], thickness: -1 }]])("refuses %j", async (params) => {
    const { kernel, boxes } = recordingKernel();
    await expect(constructBoxFromPoints(kernel, params)).rejects.toThrow();
    expect(boxes).toHaveLength(0);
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
