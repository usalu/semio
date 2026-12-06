import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import type { Vec3 } from "@semio-tech/framework/3d";
import { spatialKernelCommandFor, type SpatialKernel } from "@semio-tech/s-spatial-kernel-ts/spatial";

const runtime = await import("@semio-tech/cad-cad-ts/standards/1/subsets/any/editor/engine/runtime");
runtime.bootstrapCadModules();

type Placed = { typology: string; origin: Vec3; extent: Vec3; yaw?: number };
type Row = { interaction: string; steps: ReadonlyArray<{ event: string; point?: Vec3 }>; expect: { objects?: Placed[] } };

const fixture = JSON.parse(readFileSync(new URL("../../../../../🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🧪️tests/🧫️fixtures/🧾️interaction-commits/🔣️.json", import.meta.url), "utf8")) as { cases: Row[] };
const FAMILY = /^(building\.(building|wall|mushroomcolumn)\.place|structure\.(structure|linefem|solidfem|surfacefem)\.construct|energy\.energy\.construct(ExternalWall|Hull|Roof|Windows))/;
const rows = fixture.cases.filter((row) => FAMILY.test(row.interaction) && row.expect.objects?.length === 1);
const LINE_MEMBERS = ["building.building.placeBeam", "building.building.placeRailing"];

type Geometry = { kind: "cylinder"; base: Vec3; radius: number; height: number } | { kind: "prism"; ring: Vec3[]; height: number } | { kind: "box"; low: Vec3; high: Vec3; height: number };

async function commit(row: Row): Promise<Geometry> {
  const [a, b] = row.steps.filter((step) => step.point).map((step) => step.point!);
  const object = row.expect.objects![0]!;
  const recorded: { geometry?: Geometry; ring?: Vec3[] } = {};
  const kernel = {
    async executeCommandDiff(id: string, params: Record<string, unknown>) {
      if (id === "curve.polyline") {
        recorded.ring = params.points as Vec3[];
        return { diff: { wires: { added: [{ id: "wire-1", edgeIds: [] }] } } };
      }
      expect(id).toBe("solid.cylinder");
      const { base, radiusPoint, end } = params as { base: Vec3; radiusPoint: Vec3; end: Vec3 };
      recorded.geometry = { kind: "cylinder", base, radius: radiusPoint[0] - base[0], height: end[2] - base[2] };
      return { diff: {} };
    },
    async extrudeWireDiff(input: { distance: number }) {
      recorded.geometry = { kind: "prism", ring: recorded.ring!, height: input.distance };
      return { diff: {} };
    },
    async createBoxFromCornersDiff(input: { cornerA: Vec3; cornerB: Vec3; height: number }) {
      recorded.geometry = { kind: "box", low: input.cornerA, high: input.cornerB, height: input.height };
      return { diff: {} };
    },
  } as unknown as SpatialKernel;
  const command = spatialKernelCommandFor(`${row.interaction}From2PointsAndHeight`);
  expect(command, row.interaction).not.toBeNull();
  const params = LINE_MEMBERS.includes(row.interaction) ? { p0: a, p1: b } : { pointA: a, pointB: b, height: object.extent[2] };
  await command!(kernel, params);
  return recorded.geometry!;
}

const near = (actual: number, expected: number) => expect(actual).toBeCloseTo(expected, 9);
const pointNear = (actual: readonly number[], expected: readonly number[]) => expected.forEach((value, axis) => near(actual[axis]!, value));

describe("aec.building* commits match the shared oracle fixture", () => {
  it("covers every place and construct two-point interaction", () => {
    const interactions = new Set(rows.map((row) => row.interaction));
    expect(interactions.size).toBe(11 + 7 + 4 + 2);
    expect(interactions.has("building.building.placeColumn")).toBe(true);
    expect(interactions.has("building.building.placeWindow")).toBe(true);
    expect(interactions.has("energy.energy.constructWindows")).toBe(true);
  });

  it.each(rows.map((row) => [row.interaction, JSON.stringify(row.steps.filter((step) => step.point).map((step) => step.point)), row] as const))("%s %s", async (_name, _points, row) => {
    const object = row.expect.objects![0]!;
    const geometry = await commit(row);
    const [length, thickness, height] = object.extent;
    if (object.typology.includes("column")) {
      expect(geometry.kind).toBe("cylinder");
      const cylinder = geometry as Extract<Geometry, { kind: "cylinder" }>;
      pointNear(cylinder.base, object.origin);
      near(cylinder.radius * 2, length);
      near(cylinder.height, height);
    } else if (object.yaw !== undefined) {
      expect(geometry.kind).toBe("prism");
      const prism = geometry as Extract<Geometry, { kind: "prism" }>;
      const u = [Math.cos(object.yaw), Math.sin(object.yaw)];
      const v = [-u[1]!, u[0]!];
      near(prism.height, height);
      expect(prism.ring).toHaveLength(5);
      for (const [i, j] of [[0, 0], [1, 0], [1, 1], [0, 1]] as const) {
        const corner = [object.origin[0] + i * length * u[0]! + j * thickness * v[0]!, object.origin[1] + i * length * u[1]! + j * thickness * v[1]!];
        expect(prism.ring.some((point) => Math.hypot(point[0] - corner[0]!, point[1] - corner[1]!) < 1e-9 && point[2] === object.origin[2]), `${corner}`).toBe(true);
      }
    } else {
      expect(geometry.kind).toBe("box");
      const box = geometry as Extract<Geometry, { kind: "box" }>;
      pointNear(box.low, object.origin);
      near(box.high[0] - box.low[0], length);
      near(box.high[1] - box.low[1], thickness);
      near(box.height, height);
    }
  });
});
