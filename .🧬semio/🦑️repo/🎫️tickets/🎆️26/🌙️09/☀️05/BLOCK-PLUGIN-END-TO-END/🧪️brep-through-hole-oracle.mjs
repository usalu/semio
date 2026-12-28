import assert from "node:assert/strict";
import { Ray, Vector3 } from "three";

/** 🔎️ Checks volume and that only the opening admits a ray through the Y-up fixture. */
export function verifyThroughHoleTriangles(triangles, expectedVolume) {
  let volume = 0;
  let solidHit = false;
  const throughCut = new Ray(new Vector3(2, -1, -2), new Vector3(0, 1, 0));
  const throughWall = new Ray(new Vector3(0.5, -1, -0.5), new Vector3(0, 1, 0));
  const intersection = new Vector3();
  for (const [a, b, c] of triangles) {
    volume += a.dot(b.clone().cross(c)) / 6;
    assert.equal(throughCut.intersectTriangle(a, b, c, false, intersection), null);
    solidHit ||= throughWall.intersectTriangle(a, b, c, false, intersection) !== null;
  }
  assert.ok(solidHit, "The solid around the hole must still be present");
  assert.ok(Math.abs(volume - expectedVolume) < 1e-6);
}
