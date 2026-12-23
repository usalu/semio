import { expect, test } from "bun:test";
import loadManifold from "manifold-3d";
import fixture from "./🔣️retained-general-booleans.json";

const wasm = await loadManifold();
wasm.setup();
const { Manifold } = wasm;
type Point = [number, number, number];
const cube = (size: number, offset: number[] = [0, 0, 0]) => Manifold.cube([size, size, size]).translate(offset as Point);
const apply = (operator: string, a: InstanceType<typeof Manifold>, b: InstanceType<typeof Manifold>) =>
  operator === "brep.bool.fuse" ? a.add(b) : operator === "brep.bool.cut" ? a.subtract(b) : a.intersect(b);

test("Manifold matches the volumes of the general retained booleans", () => {
  const a = cube(fixture.cube);
  const b = cube(fixture.cube, fixture.shift);
  for (const entry of fixture.overlap) expect(apply(entry.operator, a, b).volume()).toBeCloseTo(entry.volume, 10);
  expect(apply(fixture.chain.operator, a.add(b), b).volume()).toBeCloseTo(fixture.chain.volume, 10);
  expect(apply(fixture.imported.operator, a, b).volume()).toBeCloseTo(fixture.imported.volume, 10);
  for (const entry of [fixture.separate, fixture.disjoint]) {
    const result = apply(entry.operator, a, cube(fixture.cube, entry.offset));
    expect(result.volume()).toBeCloseTo(entry.volume, 10);
    expect(result.isEmpty() ? 0 : result.decompose().length).toBe(entry.members);
  }
  const { radius, tool, offset, operator, volume } = fixture.filleted;
  const corners = [radius, fixture.cube - radius];
  const rounded = Manifold.hull(corners.flatMap((x) => corners.flatMap((y) => corners.map((z) => Manifold.sphere(radius, 128).translate([x, y, z])))));
  expect(apply(operator, rounded, cube(tool, offset)).volume()).toBeCloseTo(volume, 2);
  const cut = fixture.compoundCut;
  const result = cut.offsets.reduce((stock, place) => stock.subtract(cube(cut.tool, place)), cube(cut.target));
  expect(result.volume()).toBeCloseTo(cut.volume, 10);
});
