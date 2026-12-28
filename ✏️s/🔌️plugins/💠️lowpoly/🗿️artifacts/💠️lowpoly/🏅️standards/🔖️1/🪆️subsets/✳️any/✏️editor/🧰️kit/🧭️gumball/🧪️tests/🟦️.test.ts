/** 🧭️ The orientation fixture of the Rust kit, checked against three.js as the third-party oracle. */
import { expect, test } from "bun:test";
import { Box3, Euler, Matrix4, Quaternion, Vector3 } from "three";
import fixture from "./🔣️.json";

const close = (actual: Quaternion, expected: readonly number[]) => expect(Math.abs(actual.dot(new Quaternion(...(expected as [number, number, number, number]))))).toBeCloseTo(1, 9);

test("normal orientation is the shortest turn of Z onto the normal", () => {
  for (const { normal, frame } of fixture.normals) {
    const axis = new Vector3(...(normal as [number, number, number]));
    if (axis.lengthSq() === 0 || axis.z < 0) continue;
    close(new Quaternion().setFromUnitVectors(new Vector3(0, 0, 1), axis.normalize()), frame);
  }
});

test("local orientation is the document turn conjugated by the view's quarter turn about x", () => {
  const view = new Quaternion().setFromAxisAngle(new Vector3(1, 0, 0), Math.PI / 2);
  for (const { rotation, frame } of fixture.locals) close(view.clone().multiply(new Quaternion(...(rotation as [number, number, number, number]))).multiply(view.clone().invert()), frame);
});

test("component bounds pivot uses transformed vertices in document space", () => {
  for (const { position, rotation, scale, points, local } of fixture.boundsPivots) {
    const [x, y, z] = rotation.map(degrees => degrees * Math.PI / 180) as [number, number, number];
    const orientation = new Quaternion().setFromEuler(new Euler(x, y, z, "XYZ"));
    const placement = new Matrix4().compose(new Vector3().fromArray(position), orientation, new Vector3().fromArray(scale));
    const document = new Box3().setFromPoints(points.map(point => new Vector3().fromArray(point).applyMatrix4(placement)));
    const pivot = document.getCenter(new Vector3()).applyMatrix4(placement.clone().invert());
    pivot.toArray().forEach((value, axis) => expect(value).toBeCloseTo(local[axis]!, 9));
  }
});
