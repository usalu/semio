/** 🧭️ The orientation fixture of the Rust kit, checked against three.js as the third-party oracle. */
import { expect, test } from "bun:test";
import { Quaternion, Vector3 } from "three";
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
