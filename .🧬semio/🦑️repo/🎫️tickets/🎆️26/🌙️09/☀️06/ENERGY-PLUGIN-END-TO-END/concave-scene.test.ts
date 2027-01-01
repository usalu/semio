import { expect, test } from "bun:test";
import Ajv from "ajv";
import { ShapeUtils, Vector2 } from "three";
import fixture from "../../../../../../../✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🎬️scene/🧪️tests/🧫️fixtures/concave-scene.json";
import schema from "../../../../../../../✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🎬️scene/🧪️tests/🧫️fixtures/concave-scene.schema.json";

test("the former fan covers the notch but Three.js triangulates only the concave face", () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const vertices = fixture.ring.map(([x, y]) => new Vector2(x, y));
  const cross = (a: Vector2, b: Vector2, c: Vector2) => b.clone().sub(a).cross(c.clone().sub(a));
  const area = (triangles: number[][]) => triangles.reduce((sum, [a, b, c]) => sum + Math.abs(cross(vertices[a!]!, vertices[b!]!, vertices[c!]!)) / 2, 0);
  const fan = vertices.slice(1, -1).map((_, i) => [0, i + 1, i + 2]);
  const cut = ShapeUtils.triangulateShape(vertices, []);
  const point = new Vector2(...fixture.notch as [number, number]);
  const covers = (triangles: number[][]) => triangles.some(([a, b, c]) => {
    const [u, v, w] = [vertices[a!]!, vertices[b!]!, vertices[c!]!];
    const sides = [cross(u, v, point), cross(v, w, point), cross(w, u, point)];
    return sides.every(sign => sign >= 0) || sides.every(sign => sign <= 0);
  });
  expect(area(fan)).toBe(fixture.originalFanArea);
  expect(area(cut)).toBe(fixture.area);
  expect(covers(fan)).toBe(true);
  expect(covers(cut)).toBe(false);
});
