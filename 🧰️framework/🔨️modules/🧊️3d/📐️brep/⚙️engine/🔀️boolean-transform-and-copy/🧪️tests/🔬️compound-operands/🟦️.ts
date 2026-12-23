import { expect, test } from "bun:test";
import ManifoldModule from "manifold-3d";
import fixture from "../🧫️fixtures/compound-operands/🔣️.json";

type Vec = [number, number, number];

test("manifold-3d reproduces every compound transform and boolean volume", async () => {
  const wasm = await ManifoldModule();
  wasm.setup();
  const box = (spec: { size: number[]; translate: number[] }) => wasm.Manifold.cube(spec.size as Vec).translate(spec.translate as Vec);
  const compound = box(fixture.members[0]!).add(box(fixture.members[1]!));
  for (const row of fixture.transforms) {
    const out = row.id === "translate" ? compound.translate(row.offset as Vec) : row.id === "mirror" ? compound.mirror(row.normal as Vec) : row.id === "scale" ? compound.scale(row.factor!) : compound.translate([0, 0, 0]);
    expect([row.id, out.volume(), out.decompose().length]).toEqual([row.id, row.volume, fixture.members.length]);
  }
  for (const row of fixture.booleans) {
    const tool = box(row.tool);
    const out = row.operation === "cut" ? compound.subtract(tool) : row.operation === "intersect" ? compound.intersect(tool) : compound.add(tool);
    expect([row.id, out.volume()]).toEqual([row.id, row.volume]);
  }
});
