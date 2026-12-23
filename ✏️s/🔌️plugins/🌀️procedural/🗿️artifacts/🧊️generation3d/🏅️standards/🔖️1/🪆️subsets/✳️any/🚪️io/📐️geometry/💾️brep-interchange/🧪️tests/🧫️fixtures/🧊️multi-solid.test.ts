import { expect, test } from "bun:test";
import { BoxGeometry, Vector3 } from "three";
import fixture from "./🧊️multi-solid.json";

test("the multi-solid fixture states the volume of its disjoint boxes", () => {
  let volume = 0;
  for (const [index, { size, offset }] of fixture.boxes.entries()) {
    const geometry = new BoxGeometry(size, size, size).translate(offset, 0, 0).toNonIndexed();
    const positions = geometry.getAttribute("position");
    for (let corner = 0; corner < positions.count; corner += 3) {
      const [a, b, c] = [0, 1, 2].map((step) => new Vector3().fromBufferAttribute(positions, corner + step));
      volume += a.dot(b.cross(c)) / 6;
    }
    for (const other of fixture.boxes.slice(index + 1)) expect(Math.abs(other.offset - offset)).toBeGreaterThan((other.size + size) / 2);
  }
  expect(fixture.boxes.length).toBe(fixture.solids);
  expect(volume).toBeCloseTo(fixture.volume, 9);
});
