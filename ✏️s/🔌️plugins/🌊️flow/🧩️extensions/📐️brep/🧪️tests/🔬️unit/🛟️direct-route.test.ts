import { expect, test } from "bun:test";
import { BoxGeometry, CylinderGeometry, Vector3 } from "three";
import fixture from "./🔣️route-stock.json";

const volume = (geometry: BoxGeometry | CylinderGeometry) => {
  const flat = geometry.toNonIndexed().getAttribute("position");
  let sum = 0;
  for (let index = 0; index < flat.count; index += 3) {
    const [a, b, c] = [0, 1, 2].map((corner) => new Vector3().fromBufferAttribute(flat, index + corner));
    sum += a!.dot(b!.cross(c!)) / 6;
  }
  return Math.abs(sum);
};

test("Three reproduces the volume of the notched stock solid", () => {
  const [width, depth, height] = fixture.volume.box;
  const [radius, tall] = fixture.volume.cylinder;
  const notch = volume(new CylinderGeometry(radius, radius, tall, 4096)) / 4;
  expect(volume(new BoxGeometry(width, depth, height)) - notch).toBeCloseTo(fixture.volume.value, 4);
});
