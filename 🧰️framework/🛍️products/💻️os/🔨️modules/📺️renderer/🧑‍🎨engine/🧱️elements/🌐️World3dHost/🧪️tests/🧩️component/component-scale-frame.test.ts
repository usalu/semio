/** 🧭️ Checks the component scale gesture against Three.js in a rotated handle frame. */
import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import { Matrix4, Quaternion, Vector3 } from "three";
import { WORLD_GUMBALL_IDLE, worldComponentScaleFrameV1, worldGumballStep } from "../../🧮️gumball-math/🟦️.ts";
import fixture from "./component-scale-frame.json";
import schema from "../../🧬️schema/📐️component-scale-frame/🔣️.json";

const frame = fixture.frame as [number, number, number, number];
const origin = { position: [0, 0, 0], quaternion: [0, 0, 0, 1], scale: [1, 1, 1] } as const;

test("component scale commits the frame captured on press", () => {
  const scaleFrame = worldComponentScaleFrameV1({ selectionMode: fixture.mode, componentTransform: {}, gumballFrame: frame });
  const targets = { mode: fixture.mode, ids: fixture.ids, scaleFrame };
  const start = worldGumballStep(WORLD_GUMBALL_IDLE, { kind: "start", handle: "scaleX", pose: origin, targets, live: false, cumulative: false, transformMode: "scale" });
  const end = worldGumballStep(start.gesture, { kind: "release", handle: "scaleX", before: origin, after: { ...origin, scale: [2, 1, 1] }, targets: { ...targets, scaleFrame: [0, 0, 0, 1] } });
  expect(end.dispatch).toEqual({ action: "scaleSelection", args: { mode: fixture.mode, ids: fixture.ids, sx: 2, sy: 1, sz: 1, scaleFrame: frame } });
  expect(new Ajv2020().compile(schema)(end.dispatch?.args)).toBe(true);
  const rotation = new Matrix4().makeRotationFromQuaternion(new Quaternion(...frame).normalize());
  const scale = new Matrix4().makeScale(...fixture.factors as [number, number, number]);
  const result = new Vector3().fromArray(fixture.point).sub(new Vector3().fromArray(fixture.pivot))
    .applyMatrix4(rotation.clone().multiply(scale).multiply(rotation.clone().invert())).add(new Vector3().fromArray(fixture.pivot));
  result.toArray().forEach((value, axis) => expect(value).toBeCloseTo(fixture.expected[axis]!, 12));
});

test("object and malformed frames are omitted", () => {
  expect(worldComponentScaleFrameV1({ selectionMode: "object", gumballFrame: frame })).toBeUndefined();
  expect(worldComponentScaleFrameV1({ selectionMode: "face", componentTransform: {}, gumballFrame: [0, 0, 0, 0] })).toBeUndefined();
});
