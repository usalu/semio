/** 🧪️ three.js (third-party) computes the same placements, region and crop as `🧭️align-edits` from the shared fixture. */
import { expect, test } from "bun:test";
import { Box3, Euler, Matrix4, Plane, Quaternion, Vector3 } from "three";
import table from "../../🧫️fixtures/🔣️.json";

type Placement = { scale: number; rotationWxyz: number[]; translation: number[] };
const vector = (value: number[]) => new Vector3(value[0], value[1], value[2]);
const turn = ([w, x, y, z]: number[]) => new Quaternion(x, y, z, w);
const matrix = (placement: Placement) => new Matrix4().compose(vector(placement.translation), turn(placement.rotationWxyz), new Vector3().setScalar(placement.scale));
const close = (a: number[], b: number[]) => a.forEach((value, at) => expect(value).toBeCloseTo(b[at]!, 9));

test("typed Euler angles give three.js's XYZ quaternion", () => {
  for (const { degrees, quaternion } of table.euler) close(new Quaternion().setFromEuler(new Euler(...(degrees.map((angle) => (angle * Math.PI) / 180) as [number, number, number]), "XYZ")).toArray(), quaternion);
});

test("the scaled placement puts the two points the typed distance apart and keeps the first", () => {
  const { a, b, metres, placement } = table.scale;
  const [first, second] = [a, b].map((point) => vector(point).applyMatrix4(matrix(placement)));
  expect(first!.distanceTo(second!)).toBeCloseTo(metres, 9);
  close(first!.toArray(), vector(a).applyMatrix4(matrix(table.start)).toArray());
});

test("the picked origin lands on zero", () => close(vector(table.origin.point).applyMatrix4(matrix(table.origin.placement)).toArray(), [0, 0, 0]));

test("the picked ground plane has the cameras above it", () => {
  const [a, b, c] = table.ground.points.map(vector);
  const plane = new Plane().setFromCoplanarPoints(a!, b!, c!);
  expect(Math.abs(plane.distanceToPoint(vector(table.ground.cameras[0]!)))).toBeCloseTo(3, 9);
});

test("the stored region is the world box taken back through the placement", () => {
  const { world, stored } = table.region;
  const back = matrix(table.start).invert().multiply(new Matrix4().compose(vector(world.center), new Quaternion().fromArray(world.rotation), vector(world.size)));
  const [center, rotation, size] = [new Vector3(), new Quaternion(), new Vector3()];
  back.decompose(center, rotation, size);
  close(center.toArray(), stored.center);
  close(size.multiplyScalar(0.5).toArray(), stored.halfExtents);
  expect(Math.abs(rotation.dot(turn(stored.rotationWxyz)))).toBeCloseTo(1, 9);
});

test("points are inside the region exactly when the fixture says", () => {
  const { center, rotationWxyz, halfExtents } = table.region.stored;
  const local = new Matrix4().compose(vector(center), turn(rotationWxyz), new Vector3(1, 1, 1)).invert();
  const box = new Box3(vector(halfExtents).negate(), vector(halfExtents));
  expect(table.crop.points.map((point) => box.containsPoint(vector(point).applyMatrix4(local)))).toEqual(table.crop.inside);
});

test("a provisional instance composes the placement before its own pose", () => {
  const { position, rotation, scale, placed } = table.instance;
  const world = matrix(table.start).multiply(new Matrix4().compose(vector(position), new Quaternion().fromArray(rotation), new Vector3().setScalar(scale)));
  const [at, turned, size] = [new Vector3(), new Quaternion(), new Vector3()];
  world.decompose(at, turned, size);
  close(at.toArray(), placed.position);
  expect(Math.abs(turned.dot(new Quaternion().fromArray(placed.rotation)))).toBeCloseTo(1, 9);
  expect(size.x).toBeCloseTo(placed.scale, 9);
});

test("the refused ground picks are the ones three.js sees as nearly parallel directions", () => {
  for (const { points, accepted } of table.groundShapes) {
    const [a, b, c] = points.map(vector);
    expect(Math.sin(b!.sub(a!).angleTo(c!.sub(a!))) > 1e-3).toBe(accepted);
  }
});
