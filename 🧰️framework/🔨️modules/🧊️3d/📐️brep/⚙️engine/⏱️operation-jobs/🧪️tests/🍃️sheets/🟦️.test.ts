import { expect, test } from "bun:test";
import loadManifold from "manifold-3d";
import law from "../🧫️fixtures/🍃️sheets/🔣️.json";

const wasm = await loadManifold();
wasm.setup();
const { Manifold, CrossSection } = wasm;

const SEGMENTS = 512;
const INSIDE = 1e-6;

const solid = (shape: any) =>
  (shape.kind === "box" ? Manifold.cube(shape.size) : Manifold.cylinder(shape.height, shape.radius, shape.radius, SEGMENTS)).translate(shape.at);

const lateral = (body: any) => {
  const mesh = body.getMesh();
  let area = 0;
  for (let triangle = 0; triangle < mesh.triVerts.length; triangle += 3) {
    const [a, b, c] = [0, 1, 2].map((corner) => mesh.triVerts[triangle + corner] * mesh.numProp).map((at) => [0, 1, 2].map((axis) => mesh.vertProperties[at + axis]));
    const u = b!.map((value, axis) => value - a![axis]!);
    const v = c!.map((value, axis) => value - a![axis]!);
    const normal = [u[1]! * v[2]! - u[2]! * v[1]!, u[2]! * v[0]! - u[0]! * v[2]!, u[0]! * v[1]! - u[1]! * v[0]!];
    const length = Math.hypot(...normal);
    if (Math.abs(normal[2]!) < 0.5 * length) area += length / 2;
  }
  return area;
};

const outline = (points: number[][]) => new CrossSection([points.map(([x, y]) => [x!, y!] as [number, number])]);

const trimmed = (row: any): number => {
  if (row.sheet === "walls") {
    const { size, height } = law.sheets.walls;
    const prism = Manifold.cube([size[0]!, size[1]!, height]);
    const above = prism.trimByPlane([0, 0, 1], row.tool.at[2]);
    return row.op === "cut" ? lateral(prism) - lateral(above) : lateral(above);
  }
  const square = outline(law.sheets.square.points);
  const section = solid(row.tool).slice(law.sheets.square.points[0]![2]! - INSIDE);
  return (row.op === "cut" ? square.subtract(section) : square.intersect(section)).area();
};

const split = (row: any): number[] => {
  const sides = [row.normal, row.normal.map((value: number) => -value)];
  const offset = row.origin.reduce((sum: number, value: number, axis: number) => sum + value * row.normal[axis], 0);
  if (row.sheet === "walls") {
    const { size, height } = law.sheets.walls;
    const prism = Manifold.cube([size[0]!, size[1]!, height]);
    return sides.map((normal, side) => lateral(prism.trimByPlane(normal, side === 0 ? offset : -offset)));
  }
  const square = outline(law.sheets.square.points);
  const big = 100;
  return sides.map((normal) => {
    const half = CrossSection.square([big, 2 * big], false).translate([0, -big]).rotate((Math.atan2(normal[1], normal[0]) * 180) / Math.PI);
    return square.intersect(half.translate([row.origin[0], row.origin[1]])).area();
  });
};

test("manifold sections reproduce the analytic sheet areas", () => {
  for (const row of law.cases) {
    const areas = row.op === "split" ? split(row) : [trimmed(row)];
    areas.forEach((area, index) => expect(Math.abs(area - row.areas[index]!), `${row.name}: ${area}`).toBeLessThan(1e-3));
  }
});

test("manifold trims each member of the compound to the analytic volumes", () => {
  for (const row of law.compound.cases) {
    const offset = row.origin.reduce((sum, value, axis) => sum + value * row.normal[axis]!, 0);
    [1, -1].forEach((side, index) => {
      const volume = law.compound.boxes
        .map((shape) => solid(shape).trimByPlane(row.normal.map((value) => side * value) as [number, number, number], side * offset).volume())
        .reduce((sum, value) => sum + value, 0);
      expect(Math.abs(volume - row.volumes[index]!), `${row.name}: ${volume}`).toBeLessThan(1e-6);
    });
  }
});
