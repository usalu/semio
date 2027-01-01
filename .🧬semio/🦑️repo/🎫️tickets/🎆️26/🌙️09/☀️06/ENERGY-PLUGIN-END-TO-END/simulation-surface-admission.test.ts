import { fileURLToPath } from "node:url";
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { orient2d } from "robust-predicates";
import { ShapeUtils, Vector2, Vector3 } from "three";
import schema from "../../../../../../../✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🧪️sim/🧪️tests/🧫️fixtures/surface-admission.schema.json";
import fixture from "../../../../../../../✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🧪️sim/🧪️tests/🧫️fixtures/surface-admission.json";

type Point = [number, number];
const side = (a: Point, b: Point, c: Point) => Math.sign(orient2d(...a, ...b, ...c));
const on = (a: Point, b: Point, p: Point) => side(a, b, p) === 0 && p.every((v, i) => v >= Math.min(a[i]!, b[i]!) && v <= Math.max(a[i]!, b[i]!));

function independentSurfaceCheck(vertices: number[][]): boolean {
  const points = vertices.map(point => new Vector3(...point as [number, number, number]).sub(new Vector3(...vertices[0]! as [number, number, number])));
  const normal = points.reduce((sum, point, i) => sum.add(point.clone().cross(points[(i + 1) % points.length]!)), new Vector3()).normalize();
  const [x, y, z] = normal.toArray().map(Math.abs);
  const pairs = points.map(p => x! >= y! && x! >= z! ? [p.y, p.z] : y! >= z! ? [p.x, p.z] : [p.x, p.y]) as Point[];
  let valid = normal.lengthSq() > 0 && points.every(point => Math.abs(point.dot(normal)) <= fixture.planeToleranceM);
  for (let i = 0; i < pairs.length; i++) {
    const a = pairs[i]!, b = pairs[(i + 1) % pairs.length]!;
    if (a.every((v, axis) => v === b[axis])) valid = false;
    for (let j = i + 1; j < pairs.length; j++) {
      const c = pairs[j]!, d = pairs[(j + 1) % pairs.length]!;
      if (j === i + 1 || (i === 0 && j === pairs.length - 1)) {
        const [p, q, r] = j === i + 1 ? [a, b, d] : [c, d, b];
        if (side(p, q, r) === 0 && p.reduce((sum, v, k) => sum + (v - q[k]!) * (r[k]! - q[k]!), 0) > 0) valid = false;
      } else if (side(a, b, c) * side(a, b, d) < 0 && side(c, d, a) * side(c, d, b) < 0 || on(a, b, c) || on(a, b, d) || on(c, d, a) || on(c, d, b)) {
        valid = false;
      }
    }
  }
  return valid;
}

test("simulation surface cases agree with independent plane and exact orientation checks", () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  for (const { id, vertices, accept, grossAreaM2 } of fixture.cases) {
    expect({ id, valid: independentSurfaceCheck(vertices) }).toEqual({ id, valid: accept });
    if (grossAreaM2 !== undefined) {
      const axes = vertices.every((point) => point[1] === vertices[0]![1]) ? [0, 2] : [0, 1];
      const outline = vertices.map(point => new Vector2(point[axes[0]!]! - vertices[0]![axes[0]!]!, point[axes[1]!]! - vertices[0]![axes[1]!]!));
      const area = ShapeUtils.triangulateShape(outline, []).reduce((total, [a, b, c]) => {
        const first = outline[a!]!;
        return total + Math.abs(outline[b!]!.clone().sub(first).cross(outline[c!]!.clone().sub(first))) / 2;
      }, 0);
      expect(area).toBe(grossAreaM2);
    }
  }
});

test("registered BESTEST examples and the two-zone central-air fixture have admissible faces", async () => {
  const fixtures = new URL("../../../../../../../✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/", import.meta.url);
  const files = Array.from(new Bun.Glob("🏛️bestest-*/🔋️model.json").scanSync({ cwd: fileURLToPath(fixtures) }));
  files.push("🌬️central-air/🔣️.json");
  expect(files.length).toBeGreaterThan(10);
  let faces = 0;
  for (const file of files) {
    const source = await Bun.file(new URL(file, fixtures)).json();
    const model = source.model ?? source;
    for (const surface of model.surfaces) {
      expect({ file, id: surface.id, valid: independentSurfaceCheck(surface.vertices_m) }).toEqual({ file, id: surface.id, valid: true });
      faces++;
    }
  }
  expect(faces).toBeGreaterThan(60);
});
