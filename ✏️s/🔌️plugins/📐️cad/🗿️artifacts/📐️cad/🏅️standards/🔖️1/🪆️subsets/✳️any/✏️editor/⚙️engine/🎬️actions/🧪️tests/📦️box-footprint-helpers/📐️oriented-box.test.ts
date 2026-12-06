import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import type { Vec3 } from "@semio-tech/framework/3d";
import { applyModelDiff } from "@semio-tech/s-spatial-kernel-ts/spatial";
import { Model } from "@semio-tech/s-spatial-kernel-ts/geometry/model";
import { boxModelDiff, preciseSpatialKernelMath } from "@semio-tech/s-spatial-kernel-ts/preview";
import { boxHandle } from "@semio-tech/s-spatial-kernel-ts/semio";
import { executeActionCapability } from "../../🏃️action-execution/🟦️.ts";

type OracleBox = { readonly typology: string; readonly origin: Vec3; readonly extent: Vec3; readonly yaw?: number };
const fixture = JSON.parse(readFileSync(new URL("../../../🕹️interaction/🧪️tests/🧫️fixtures/🧾️interaction-commits/🔣️.json", import.meta.url), "utf8")) as { cases: readonly { interaction: string; expect: { objects?: readonly OracleBox[] } }[] };
const orientedBoxes: readonly OracleBox[] = fixture.cases.filter((entry) => entry.interaction === "primitive.box").flatMap((entry) => entry.expect.objects ?? []).filter((box) => box.yaw !== undefined);

const oracleCorners = (box: OracleBox): number[][] => {
  const [unit, normal] = [[Math.cos(box.yaw!), Math.sin(box.yaw!)], [-Math.sin(box.yaw!), Math.cos(box.yaw!)]];
  return [0, box.extent[2]].flatMap((z) => [[0, 0], [box.extent[0], 0], [box.extent[0], box.extent[1]], [0, box.extent[1]]].map(([u, v]) => [box.origin[0] + u! * unit[0]! + v! * normal[0]!, box.origin[1] + u! * unit[1]! + v! * normal[1]!, box.origin[2] + z]));
};
const sorted = (points: readonly (readonly number[])[]): number[][] => points.map((point) => [...point]).sort((a, b) => a[0]! - b[0]! || a[1]! - b[1]! || a[2]! - b[2]!);
const input = (box: OracleBox) => ({ cornerA: box.origin, cornerB: [box.origin[0] + box.extent[0], box.origin[1] + box.extent[1], box.origin[2]] as Vec3, height: box.extent[2], yaw: box.yaw });

describe("oriented box commit", () => {
  it("the oracle fixture carries oriented boxes", () => {
    expect(orientedBoxes.length).toBeGreaterThanOrEqual(2);
  });

  it("boxModelDiff places the eight vertices where the oracle's frame puts them and drops the axis-aligned primitive", () => {
    for (const box of orientedBoxes) {
      const diff = boxModelDiff(input(box), "oriented-box" as never);
      const actual = sorted((diff.vertices?.added ?? []).map((vertex) => [...vertex.position]));
      const expected = sorted(oracleCorners(box));
      expect(actual).toHaveLength(8);
      actual.forEach((point, index) => point.forEach((value, axis) => expect(value).toBeCloseTo(expected[index]![axis]!, 9)));
      expect(diff.solids?.added?.[0]).not.toHaveProperty("solid");
      const model = new Model();
      applyModelDiff(model, diff);
      expect(Object.keys(model.vertices)).toHaveLength(8);
    }
  });

  it("keeps the persisted primitive for an unrotated box", () => {
    const diff = boxModelDiff({ cornerA: [0, 0, 0], cornerB: [2, 3, 0], height: 4 }, "plain-box" as never);
    expect(diff.solids?.added?.[0]).toHaveProperty("solid");
  });

  it("runs primitive.createBoxFromCorners with the yaw commit param through the action runtime", async () => {
    const [box] = orientedBoxes;
    const kernel = { createBoxFromCorners: async () => "box-1" };
    const { cornerA, cornerB, height, yaw } = input(box!);
    const result = (await executeActionCapability("primitive.createBoxFromCorners", { cornerA, cornerB, height, yaw }, {}, { kernel, preview: preciseSpatialKernelMath, model: {} } as never)) as { diff: ReturnType<typeof boxModelDiff> };
    const actual = sorted((result.diff.vertices?.added ?? []).map((vertex) => [...vertex.position]));
    const expected = sorted(oracleCorners(box!));
    actual.forEach((point, index) => point.forEach((value, axis) => expect(value).toBeCloseTo(expected[index]![axis]!, 9)));
  });

  it("lays the box preview out at the oracle's center with the frame's yaw and local scale", () => {
    for (const box of orientedBoxes) {
      const { cornerA, cornerB, height, yaw } = input(box);
      const layout = preciseSpatialKernelMath.computeBoxPreviewLayout(cornerA, cornerB, height, yaw);
      const corners = oracleCorners(box);
      expect(layout.position[0]).toBeCloseTo(corners.reduce((sum, point) => sum + point[0]!, 0) / 8, 9);
      expect(layout.position[1]).toBeCloseTo(corners.reduce((sum, point) => sum + point[1]!, 0) / 8, 9);
      expect(layout.position[2]).toBeCloseTo(box.origin[2] + box.extent[2] / 2, 9);
      expect(layout.yaw).toBe(box.yaw);
      box.extent.forEach((value, axis) => expect(layout.scale[axis]).toBeCloseTo(value, 9));
    }
    expect(preciseSpatialKernelMath.computeBoxPreviewLayout([0, 0, 0], [2, 1, 0], 1).yaw).toBe(0);
  });

  it("builds the owned-kernel box handle as box, rotate about Z, translate to the minimum corner", async () => {
    const [box] = orientedBoxes;
    const calls: { readonly op: string; readonly args: Record<string, unknown> }[] = [];
    const invoke = (async (op: string, args: Record<string, unknown>) => {
      calls.push({ op, args });
      return { handle: `${op}-${calls.length}` };
    }) as never;
    const handle = await boxHandle(invoke, input(box!));
    expect(calls.map((call) => call.op)).toEqual(["box", "rotate", "translate"]);
    expect(calls[0]!.args).toMatchObject({ width: box!.extent[0], depth: box!.extent[1], height: box!.extent[2] });
    expect(calls[1]!.args).toMatchObject({ axis: [0, 0, 1], angle: box!.yaw });
    expect(calls[2]!.args.offset).toEqual(box!.origin);
    expect(handle).toBe("translate-3");
    calls.length = 0;
    await boxHandle(invoke, { cornerA: [0, 0, 0], cornerB: [1, 1, 0], height: 1 });
    expect(calls.map((call) => call.op)).toEqual(["box", "translate"]);
  });
});
