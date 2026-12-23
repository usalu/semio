import { expect, test } from "bun:test";
import loadManifold from "manifold-3d";
import { Box3, BoxGeometry, Vector3 } from "three";
import rows from "./import-adjustments.tsv" with { type: "text" };

const wasm = await loadManifold();
wasm.setup();

const si: Record<string, number> = { $: 1e3, ".HECTO.": 1e5, ".MILLI.": 1 };

function millimetres(declaration: string): number | undefined {
  const instances = new Map<string, string>([["0", declaration.split(";")[0]!]]);
  for (const [, id, body] of declaration.matchAll(/#(\d+) = ([^;]+);/g)) instances.set(id!, body!);
  const read = (id: string): number | undefined => {
    const body = instances.get(id);
    if (body === undefined) return undefined;
    const conversion = body.match(/CONVERSION_BASED_UNIT\('[^']*',#(\d+)\)/);
    if (!conversion) return si[body.match(/SI_UNIT\(([^,]+),/)![1]!];
    const measure = instances.get(conversion[1]!)?.match(/LENGTH_MEASURE\(([^)]+)\),#(\d+)/);
    const base = measure && read(measure[2]!);
    return base === undefined || base === null ? undefined : Number(measure![1]) * base;
  };
  return read("0");
}

test("the unit chain and the box measures agree with the fixture", () => {
  for (const row of rows.trim().split("\n")) {
    const [name, declaration, expected, code] = row.split("\t");
    const factor = Number(expected);
    const read = millimetres(declaration!);
    expect(read === undefined, name).toBe(code === "step.import.length-unit-assumed");
    expect((read ?? 1) / factor, name).toBeCloseTo(1, 12);
    expect(wasm.Manifold.cube([2, 3, 4]).scale([factor, factor, factor]).volume() / (24 * factor ** 3), name).toBeCloseTo(1, 9);
    const region = new Box3().setFromBufferAttribute(new BoxGeometry(2, 3, 4).scale(factor, factor, factor).getAttribute("position") as never);
    expect(region.getSize(new Vector3()).z / factor, name).toBeCloseTo(4, 6);
  }
});
