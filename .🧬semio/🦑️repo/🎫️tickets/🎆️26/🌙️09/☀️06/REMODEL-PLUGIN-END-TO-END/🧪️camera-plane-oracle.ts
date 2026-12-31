import { Matrix3, Quaternion, Vector3 } from "three";
import { readFileSync } from "node:fs";

const path = "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🎥️views/🧫️fixtures/camera-plane.json";
const fixture = JSON.parse(readFileSync(path, "utf8"));
const inverse = new Matrix3().set(fixture.fx, fixture.skew, fixture.cx, 0, fixture.fy, fixture.cy, 0, 0, 1).invert();
const pixels = [[0, 0], [fixture.width, 0], [fixture.width, fixture.height], [0, fixture.height]];
const close = (a: number, b: number) => Math.abs(a - b) < 1e-6;
for (const [index, [x, y]] of pixels.entries()) {
  const actual = new Vector3(x, y, 1).applyMatrix3(inverse).toArray();
  if (!actual.every((value, axis) => close(value, fixture.corners[index][axis]))) throw new Error(`corner ${index}: ${actual}`);
}
const [w, x, y, z] = fixture.rotationWxyz;
const actual = new Quaternion(x, y, z, w).normalize().toArray();
if (!actual.every((value, axis) => close(value, fixture.normalizedRotationXyzw[axis]))) throw new Error(`rotation: ${actual}`);
console.log("Three.js camera-plane oracle passed");
