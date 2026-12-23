import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import { glMatrix, mat2d, vec2 } from "gl-matrix";
import fixture from "../🧫️fixtures/geometry.json";
import schema from "../🧫️fixtures/geometry.schema.json";

glMatrix.setMatrixArrayType(Array);

type Shape = any;
type Box = [number, number, number, number];
type Region = (x: number, y: number) => boolean;

function place(ops: any[], outer = mat2d.create()): mat2d {
  const matrix = mat2d.create();
  for (const op of ops) {
    const step = mat2d.create();
    if (op.translate) mat2d.fromTranslation(step, op.translate);
    else if (op.scale) mat2d.fromScaling(step, op.scale);
    else mat2d.fromRotation(step, op.rotate);
    mat2d.multiply(matrix, step, matrix);
  }
  return mat2d.multiply(matrix, outer, matrix);
}

function outline(shape: Shape): [number, number][] {
  if (shape.rect) {
    const [x, y, w, h] = shape.rect;
    return [[x, y], [x + w, y], [x + w, y + h], [x, y + h]];
  }
  if (shape.line) return [[shape.line[0], shape.line[1]], [shape.line[2], shape.line[3]]];
  if (shape.circle || shape.ellipse) {
    const [cx, cy, rx, ry = rx] = shape.circle ?? shape.ellipse;
    return Array.from({ length: 100000 }, (_, i) => [cx + rx * Math.cos((i / 100000) * 2 * Math.PI), cy + ry * Math.sin((i / 100000) * 2 * Math.PI)]);
  }
  return shape.polygon ?? shape.polyline;
}

function box(points: Iterable<ArrayLike<number>>, into: Box = [Infinity, Infinity, -Infinity, -Infinity]): Box {
  for (const p of points) into.splice(0, 4, Math.min(into[0], p[0]!), Math.min(into[1], p[1]!), Math.max(into[2], p[0]!), Math.max(into[3], p[1]!));
  return into;
}

function world(shape: Shape, outer = mat2d.create()): number[][] {
  const matrix = place(shape.ops, outer);
  if (shape.group) return shape.group.flatMap((child: Shape) => world(child, matrix));
  return outline(shape).map((p) => [...vec2.transformMat2d(vec2.create(), p, matrix)]);
}

function region(shape: Shape, edges: [number[], number[]], outer = mat2d.create()): Region {
  const matrix = place(shape.ops, outer);
  const inside: Region = shape.group
    ? ((children: Region[]) => (x: number, y: number) => children.some((child) => child(x, y)))(shape.group.map((child: Shape) => region(child, edges, matrix)))
    : ((bounds: Box) => {
        edges[0].push(bounds[0], bounds[2]);
        edges[1].push(bounds[1], bounds[3]);
        return (x: number, y: number) => x > bounds[0] && x < bounds[2] && y > bounds[1] && y < bounds[3];
      })(box(outline(shape).map((p) => vec2.transformMat2d(vec2.create(), p, matrix))));
  if (!shape.clip) return inside;
  const clip = region(shape.clip, edges, outer);
  return (x, y) => inside(x, y) && clip(x, y);
}

function measure(inside: Region, edges: [number[], number[]]): { area: number; bounds: Box } {
  const [xs, ys] = edges.map((list) => [...new Set(list)].sort((a, b) => a - b)) as [number[], number[]];
  let area = 0;
  const bounds: Box = [Infinity, Infinity, -Infinity, -Infinity];
  for (let i = 1; i < xs.length; i += 1)
    for (let j = 1; j < ys.length; j += 1)
      if (inside((xs[i - 1]! + xs[i]!) / 2, (ys[j - 1]! + ys[j]!) / 2)) {
        area += (xs[i]! - xs[i - 1]!) * (ys[j]! - ys[j - 1]!);
        box([[xs[i - 1]!, ys[j - 1]!], [xs[i]!, ys[j]!]], bounds);
      }
  return { area, bounds };
}

const close = (actual: ArrayLike<number>, expected: ArrayLike<number>, digits = 9) => Array.from(expected).forEach((value, i) => expect(actual[i]!).toBeCloseTo(value, digits));

test("the geometry fixture matches its schema", () => {
  const validate = new Ajv2020({ strict: false }).compile(schema);
  expect(validate(fixture) || validate.errors).toBe(true);
});

test("painted points are the plain matrix product of the steps in node order", () => {
  for (const row of fixture.order) {
    const matrix = place(row.steps);
    row.points.forEach((point, i) => close(vec2.transformMat2d(vec2.create(), point as [number, number], matrix), row.painted[i] as number[], 6));
  }
});

test("later operators act on the result of earlier ones", () => {
  for (const row of fixture.compose) close(place((row.shape as Shape).ops), row.matrix);
});

test("page bounds follow the placed geometry", () => {
  for (const row of fixture.bounds) {
    const [, , x, y] = box(world(row.shape));
    close([Math.max(512, x), Math.max(512, y)], row.page as number[], 4);
  }
});

test("clips intersect, follow the target and stay where their operand is placed", () => {
  for (const row of fixture.clips) {
    const target = row.target as Shape;
    const after = place(row.after);
    const leaves: mat2d[] = target.group ? target.group.map((leaf: Shape) => place(leaf.ops, place(target.ops, after))) : [place(target.ops, after)];
    const edges: [number[], number[]] = [[], []];
    const regions = row.clips.map((clip) => region(clip, edges, after));
    const measured = measure((x, y) => regions.every((inside) => inside(x, y)), edges);
    if (row.nodes.length === 0) expect(measured.area).toBe(0);
    row.nodes.forEach((node, i) => {
      close(measured.bounds, node.world);
      const inverse = mat2d.invert(mat2d.create(), leaves[i]!)!;
      const [a, b, c, d] = node.world;
      close(box([[a!, b!], [c!, d!]].map((p) => vec2.transformMat2d(vec2.create(), p as [number, number], inverse))), node.local);
      expect(measured.area).toBeCloseTo(node.area, 9);
    });
  }
});

test("boolean results use the placed operands", () => {
  for (const row of fixture.booleans) {
    const operands = row.operands as Shape[];
    if (operands.every((operand) => operand.circle)) {
      expect(operands.reduce((sum, operand) => sum + Math.PI * operand.circle[2] ** 2, 0)).toBeCloseTo(row.area, 12);
      close(box(operands.flatMap((operand) => world(operand))), row.bounds, 6);
      continue;
    }
    const edges: [number[], number[]] = [[], []];
    const [a, b] = operands.map((operand) => region(operand, edges)) as [Region, Region];
    const combine = { union: (x: number, y: number) => a(x, y) || b(x, y), difference: (x: number, y: number) => a(x, y) && !b(x, y), intersection: (x: number, y: number) => a(x, y) && b(x, y), xor: (x: number, y: number) => a(x, y) !== b(x, y) };
    const measured = measure(combine[row.operation as keyof typeof combine], edges);
    expect(measured.area).toBeCloseTo(row.area, 9);
    close(measured.bounds, row.bounds);
  }
});

test("every refusal speaks English and German", () => {
  for (const row of fixture.refusals) expect(row.en).not.toBe(row.de);
});
