/** 🔐️ Gumball lock, typed values and readout on the fixture the wgpu world's law reads too, with three.js as the projection oracle. */
import { expect, test } from "bun:test";
import { Quaternion, Vector3 } from "three";
import { WORLD_GUMBALL_UNLOCKED, worldGumballConstrainPoseV1, worldGumballConstrainV1, worldGumballLockKeyV1, worldGumballReadoutV1, type WorldGumballLockV1, type WorldGumballMotionV1 } from "../../🔐️gumball-lock/🟦️.ts";
import fixture from "../../🧫️fixtures/🔐️gumball-lock.json";

const typed = (keys: readonly (readonly (string | boolean)[])[]): WorldGumballLockV1 => keys.reduce<WorldGumballLockV1>((lock, [key, shift]) => worldGumballLockKeyV1(lock, key as string, shift as boolean) ?? lock, WORLD_GUMBALL_UNLOCKED);
const close = (actual: readonly number[], expected: readonly number[]) => expected.forEach((value, at) => expect(actual[at]!).toBeCloseTo(value, 9));

test("keys lock axes and planes and type numbers", () => {
  for (const { keys, axis, plane, typed: text } of fixture.keys) expect(typed(keys)).toEqual({ axis: axis as 0 | 1 | 2 | null, plane, typed: text });
  for (const key of fixture.unhandled) expect(worldGumballLockKeyV1(WORLD_GUMBALL_UNLOCKED, key, false)).toBeNull();
});

test("locked motions", () => {
  for (const { name, keys, frame, motion, expected } of fixture.motions) {
    const result = worldGumballConstrainV1(typed(keys), motion as unknown as WorldGumballMotionV1, frame) as Record<string, unknown>;
    const want = expected as Record<string, unknown>;
    expect(result.kind, name).toBe(want.kind);
    for (const field of ["vector", "axis", "factors"]) if (field in want) close(result[field] as number[], want[field] as number[]);
    if ("angle" in want) expect(result.angle as number).toBeCloseTo(want.angle as number, 9);
  }
});

test("axis and plane locks project like three.js", () => {
  const frame = new Quaternion().setFromAxisAngle(new Vector3(1, 2, 3).normalize(), 0.7);
  const vector = new Vector3(0.4, -1.3, 2.1);
  for (const [at, name] of (["x", "y", "z"] as const).entries()) {
    const axis = new Vector3().setComponent(at, 1).applyQuaternion(frame);
    for (const plane of [false, true]) {
      const oracle = plane ? vector.clone().projectOnPlane(axis) : vector.clone().projectOnVector(axis);
      const result = worldGumballConstrainV1(typed([[name, plane]]), { kind: "translate", vector: vector.toArray() }, frame.toArray());
      close((result as unknown as { vector: number[] }).vector, oracle.toArray());
    }
  }
});

test("readouts in English and German", () => {
  for (const { keys, motion, en, de } of fixture.readouts) {
    const lock = typed(keys);
    expect(worldGumballReadoutV1(lock, motion as unknown as WorldGumballMotionV1, [0, 0, 0, 1], "en")).toBe(en);
    expect(worldGumballReadoutV1(lock, motion as unknown as WorldGumballMotionV1, [0, 0, 0, 1], "de")).toBe(de);
    expect(worldGumballReadoutV1(lock, motion as unknown as WorldGumballMotionV1, [0, 0, 0, 1], "")).toBe(`${en} | ${de}`);
  }
});

test("a locked drag pose moves along the axis and a locked turn composes in the frame", () => {
  const frame = new Quaternion().setFromAxisAngle(new Vector3(0, 0, 1), Math.PI / 2);
  const before = { position: [1, 1, 1] as const, quaternion: frame.toArray() as [number, number, number, number], scale: [1, 1, 1] as const };
  const moved = worldGumballConstrainPoseV1(typed([["x", false]]), "moveXY", before, { ...before, position: [2, 3, 1] });
  close(moved.pose.position, [1, 3, 1]);
  const turned = new Quaternion().setFromAxisAngle(new Vector3(0, 0, 1), 0.3).multiply(frame);
  const locked = worldGumballConstrainPoseV1(typed([["x", false]]), "rotateZ", before, { ...before, quaternion: turned.toArray() as [number, number, number, number] });
  const oracle = new Quaternion().setFromAxisAngle(new Vector3(1, 0, 0).applyQuaternion(frame), 0.3).multiply(frame);
  expect(Math.abs(new Quaternion(...locked.pose.quaternion).dot(oracle))).toBeCloseTo(1, 9);
});
