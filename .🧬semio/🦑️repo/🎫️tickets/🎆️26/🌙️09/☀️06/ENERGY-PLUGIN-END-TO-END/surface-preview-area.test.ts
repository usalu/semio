import { expect, test } from "bun:test";
import Ajv from "ajv";
import { ShapeUtils, Vector2 } from "three";
import schema from "../../../../../../../✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🧪️tests/🧫️fixtures/surface-area.schema.json";
import fixture from "../../../../../../../✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🧪️tests/🧫️fixtures/surface-area.json";

test("the surface inspector area fixture agrees with Three.js triangulation", () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const corners = fixture.valid.map(([x, y]) => new Vector2(x, y));
  for (const ring of [corners, [...corners.slice(4), ...corners.slice(0, 4)], [...corners].reverse()]) {
    const triangles = ShapeUtils.triangulateShape(ring, []);
    const area = triangles.reduce((sum, [a, b, c]) => {
      const first = ring[a!]!, second = ring[b!]!, third = ring[c!]!;
      return sum + Math.abs(second.clone().sub(first).cross(third.clone().sub(first))) / 2;
    }, 0);
    expect(area).toBe(fixture.area);
    expect((area / (0.3048 ** 2)).toFixed(2)).toBe("107.64");
  }
  const [a, b, c, d] = fixture.invalid.map(([x, y]) => new Vector2(x, y));
  const cross = (a: Vector2, b: Vector2, p: Vector2) => b.clone().sub(a).cross(p.clone().sub(a));
  expect(cross(a!, b!, c!) * cross(a!, b!, d!)).toBeLessThan(0);
  expect(cross(c!, d!, a!) * cross(c!, d!, b!)).toBeLessThan(0);
});
