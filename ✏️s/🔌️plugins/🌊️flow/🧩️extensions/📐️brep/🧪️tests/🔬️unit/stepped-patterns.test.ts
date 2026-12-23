import { expect, test } from "bun:test";
import loadManifold from "manifold-3d";
import fixture from "./🔣️stepped-patterns.json";

const manifold = await loadManifold();
manifold.setup();
const { Manifold } = manifold;

const [width, depth, height] = fixture.source.box as [number, number, number];
const source = () => Manifold.cube([width, depth, height]).subtract(Manifold.cylinder(height, fixture.source.radius, fixture.source.radius, 4096));

type Inputs = { direction?: number[]; spacing?: number; count?: number; dirX?: number[]; dirY?: number[]; spacingX?: number; spacingY?: number; countX?: number; countY?: number };

const along = (direction: number[], distance: number) => direction.map((axis) => axis * distance) as [number, number, number];

const copies = (operator: string, inputs: Inputs) => {
  if (operator.endsWith("linearPattern")) return Array.from({ length: inputs.count! }, (_, i) => source().translate(along(inputs.direction!, inputs.spacing! * i)));
  if (operator.endsWith("circularPattern")) return Array.from({ length: inputs.count! }, (_, i) => source().rotate([0, 0, (360 * i) / inputs.count!]));
  return Array.from({ length: inputs.countX! }, (_, i) => Array.from({ length: inputs.countY! }, (_, j) => {
    const x = along(inputs.dirX!, inputs.spacingX! * i);
    const y = along(inputs.dirY!, inputs.spacingY! * j);
    return source().translate([x[0] + y[0], x[1] + y[1], x[2] + y[2]]);
  })).flat();
};

test("manifold reproduces the volume of every pattern", () => {
  for (const row of fixture.cases) {
    const built = copies(row.operator, row.inputs);
    expect(built.length).toBe(row.instances);
    expect(Manifold.union(built).volume()).toBeCloseTo(row.volume, 3);
  }
});
