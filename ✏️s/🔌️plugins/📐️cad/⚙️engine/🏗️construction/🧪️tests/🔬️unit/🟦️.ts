import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import type { Vec3 } from "@semio-tech/framework/3d";
import { Model } from "@semio-tech/s-spatial-kernel-ts/geometry/model";
import type { SpatialKernel } from "@semio-tech/s-spatial-kernel-ts/spatial";
import { constructBoxFromPoints, constructColumn, constructLinearPrism, constructPrismFromCurve } from "../../🟦️.ts";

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

type CommitCase = { interaction: string; steps: ReadonlyArray<{ point?: Vec3 }>; expect: { objects?: ReadonlyArray<{ origin: Vec3; extent: Vec3; yaw?: number }> } };

const commits = (JSON.parse(readFileSync(new URL("../../../../🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🧪️tests/🧫️fixtures/🧾️interaction-commits/🔣️.json", import.meta.url), "utf8")) as { cases: CommitCase[] }).cases;

function concreteCases(interaction: string) {
  return commits.filter((row) => row.interaction === interaction).map((row) => {
    const [a, b] = row.steps.filter((step) => step.point).map((step) => step.point!);
    return { a: a!, b: b!, object: row.expect.objects![0]! };
  });
}

describe("concrete interactions commit the oracle geometry", () => {
  it("has oracle cases for both", () => {
    expect(concreteCases("building.wall.placeConcreteWall").length).toBeGreaterThanOrEqual(2);
    expect(concreteCases("building.mushroomcolumn.placeMushroomColumn").length).toBeGreaterThanOrEqual(2);
  });

  it.each(concreteCases("building.wall.placeConcreteWall"))("wall footprint matches oracle corners for $a to $b", async ({ a, b, object }) => {
    const { kernel, polylines, extrusions } = recordingKernel();
    await constructLinearPrism(kernel, { pointA: a, pointB: b });
    const span = Math.hypot(b[0] - a[0], b[1] - a[1]);
    const u = [Math.cos(object.yaw!), Math.sin(object.yaw!)];
    const v = [-u[1]!, u[0]!];
    const [length, thickness, height] = object.extent;
    expect(span).toBeCloseTo(length, 9);
    expect(extrusions[0]!.distance).toBeCloseTo(height, 9);
    const ring = polylines[0]!.slice(0, -1);
    expect(ring).toHaveLength(4);
    for (const [i, j] of [[0, 0], [1, 0], [1, 1], [0, 1]] as const) {
      const corner = [object.origin[0] + i * length * u[0]! + j * thickness * v[0]!, object.origin[1] + i * length * u[1]! + j * thickness * v[1]!];
      expect(ring.some((point) => Math.hypot(point[0] - corner[0]!, point[1] - corner[1]!) < 1e-9)).toBe(true);
    }
  });

  it.each(concreteCases("building.mushroomcolumn.placeMushroomColumn"))("column cylinder matches oracle for $a", async ({ a, object }) => {
    const calls: Array<{ id: string; params: Record<string, unknown> }> = [];
    const kernel = { async executeCommandDiff(id: string, params: Record<string, unknown>) { calls.push({ id, params }); return { diff: {} }; } } as unknown as SpatialKernel;
    await constructColumn(kernel, { pointA: a });
    expect(calls).toHaveLength(1);
    expect(calls[0]!.id).toBe("solid.cylinder");
    const { base, radiusPoint, end } = calls[0]!.params as { base: Vec3; radiusPoint: Vec3; end: Vec3 };
    expect(base).toEqual(object.origin);
    expect(radiusPoint[0] - base[0]).toBeCloseTo(object.extent[0] / 2, 9);
    expect(end[2] - base[2]).toBeCloseTo(object.extent[2], 9);
  });
});
