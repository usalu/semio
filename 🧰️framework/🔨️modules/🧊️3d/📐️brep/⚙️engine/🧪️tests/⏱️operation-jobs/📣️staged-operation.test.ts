import { expect, test } from "bun:test";
import { ExtrudeGeometry, Shape, Vector2, Vector3 } from "three";
import fixture from "../🧫️fixtures/🪜️staged-operation/🔣️.json";

test("Three reproduces the volume of the inward offset prism", () => {
  const { sides, radius, height } = fixture.prism;
  const inner = radius - fixture.inwardOffset / Math.cos(Math.PI / sides);
  const corners = Array.from({ length: sides }, (_, index) => new Vector2(Math.cos((index / sides) * Math.PI * 2), Math.sin((index / sides) * Math.PI * 2)).multiplyScalar(inner));
  const position = new ExtrudeGeometry(new Shape(corners), { depth: height - 2 * fixture.inwardOffset, bevelEnabled: false }).getAttribute("position");
  const [a, b, c] = [new Vector3(), new Vector3(), new Vector3()];
  let volume = 0;
  for (let vertex = 0; vertex < position.count; vertex += 3) {
    volume += a.fromBufferAttribute(position, vertex).dot(b.fromBufferAttribute(position, vertex + 1).cross(c.fromBufferAttribute(position, vertex + 2))) / 6;
  }
  expect(Math.abs(volume) / fixture.offsetVolume).toBeCloseTo(1, 5);
});
