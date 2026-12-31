/** 🧷️ The capture-prior fixture checked with three.js (camera-to-world pose, plane seen by a pinhole camera). */
import { expect, test } from "bun:test";
import { Matrix4, Plane, Quaternion, Ray, Vector3 } from "three";
import fixture from "../../../🩺️capture/🧪️tests/🧫️fixtures/🧷️capture-priors.json";

test("the camera-to-world pose inverts to the world-to-camera transform", () => {
  const { centre, rotationWxyz: [w, x, y, z], points } = fixture.pose;
  const toWorld = new Matrix4().compose(new Vector3(...centre), new Quaternion(x, y, z, w), new Vector3(1, 1, 1));
  const toCamera = toWorld.clone().invert();
  const rotation = new Quaternion(x, y, z, w).invert();
  const translation = new Vector3(...centre).applyQuaternion(rotation).negate();
  for (const point of points) {
    const expected = new Vector3(...point).applyMatrix4(toCamera);
    const actual = new Vector3(...point).applyQuaternion(rotation).add(translation);
    expect(actual.distanceTo(expected)).toBeLessThan(1e-9);
  }
});

test("every ray of the camera meets the measured plane in front of it", () => {
  const { width, height, focal, planeNormal, planeDistance } = fixture.depth;
  const normal = new Vector3(...planeNormal).normalize();
  const plane = new Plane(normal, planeDistance);
  for (let row = 0; row < height; row++)
    for (let column = 0; column < width; column++) {
      const ray = new Ray(new Vector3(), new Vector3((column - (width - 1) / 2) / focal, (row - (height - 1) / 2) / focal, 1).normalize());
      const hit = ray.intersectPlane(plane, new Vector3());
      expect(hit).not.toBeNull();
      expect(hit!.z).toBeGreaterThan(0);
      expect(normal.dot(hit!)).toBeCloseTo(-planeDistance, 9);
    }
});
