/** 🔭️ The CAD view-command fixture checked against three.js, the third-party oracle of the Rust view math. */
import assert from "node:assert/strict";
import { Matrix4, Plane, Quaternion, Vector3 } from "three";
import fixture from "../🧫️fixtures/🔭️view-commands/🔣️.json" with { type: "json" };

const vector = (value: readonly number[]): Vector3 => new Vector3(value[0], value[1], value[2]);

const close = (left: Vector3, right: readonly number[]): void => assert(left.distanceTo(vector(right)) < 1e-9, `${left.toArray().join(",")} != ${right.join(",")}`);

export function testCadViewCommandFixtureAgainstThree(): void {
  for (const row of fixture.placed) {
    const [x, y, z, w] = row.orientation;
    close(vector(row.point).applyMatrix4(new Matrix4().compose(vector(row.origin), new Quaternion(x, y, z, w), vector(row.scale))), row.expected);
  }
  const { camera, target, views } = fixture.standardViews;
  const distance = vector(camera.position).distanceTo(vector(camera.target));
  const axes: Record<string, readonly [number, number, number]> = { top: [0, 0, 1], bottom: [0, 0, -1], front: [0, -1, 0], back: [0, 1, 0], left: [-1, 0, 0], right: [1, 0, 0] };
  for (const row of views) close(vector(target).addScaledVector(vector(axes[row.view]!), distance), row.position);
  for (const row of fixture.sections) {
    const axis = vector([0, 1, 2].map((index) => (["x", "y", "z"][index] === row.axis ? 1 : 0)));
    const plane = new Plane().setFromNormalAndCoplanarPoint(axis.clone().multiplyScalar(row.flipped ? 1 : -1), axis.clone().multiplyScalar(row.offset));
    close(plane.normal, row.plane.slice(0, 3));
    assert(Math.abs(plane.constant - row.plane[3]!) < 1e-9);
    for (const point of row.kept) assert(plane.distanceToPoint(vector(point)) >= 0);
    for (const point of row.removed) assert(plane.distanceToPoint(vector(point)) < 0);
  }
}
