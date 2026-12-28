import { expect, test } from "bun:test";
import { Quaternion, Vector3 } from "three";
import { worldComponentScaleFrameV1, worldGumballStep, WORLD_GUMBALL_IDLE } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧮️gumball-math/🟦️.ts";
import fixture from "./world-gumball-fixture.json" with { type: "json" };

test("component scale previews and commits retain the same frame throughout the gesture", () => {
  const shape = fixture.frame as [number, number, number, number];
  const frame = worldComponentScaleFrameV1({ selectionMode: "face", componentTransforms: [{}], gumballFrame: shape });
  expect(frame).toEqual(shape);
  expect(frame).not.toBe(shape);
  expect(worldComponentScaleFrameV1({ selectionMode: "object", componentTransform: {}, gumballFrame: shape })).toBeUndefined();
  expect(worldComponentScaleFrameV1({ selectionMode: "face", componentTransform: {}, gumballFrame: [0,0,0,0] })).toBeUndefined();
  expect(worldComponentScaleFrameV1({ selectionMode: "face", gumballFrame: shape })).toBeUndefined();
  const targets = { mode: "face", ids: ["one"], scaleFrame: frame! };
  const pose = { position: [0, 0, 0], quaternion: [0, 0, 0, 1], scale: [1, 1, 1] } as const;
  const start = worldGumballStep(WORLD_GUMBALL_IDLE, { kind: "start", live: false, cumulative: false, transformMode: "scale", handle: "scaleX", pose, targets });
  const result = worldGumballStep(start.gesture, { kind: "release", handle: "scaleX", before: pose, after: { ...pose, scale: [2,1,1] }, targets: { mode: "object", ids: ["two"] } });
  expect(result.dispatch?.action).toBe("scaleSelection");
  expect(result.dispatch?.args.scaleFrame).toEqual(shape);
  expect(result.dispatch?.args.ids).toEqual(["one"]);
  const rotation = new Quaternion(...shape);
  const x = new Vector3(1,0,0).applyQuaternion(rotation).toArray();
  for (const [index, value] of x.entries()) expect(value).toBeCloseTo(fixture.worldX[index]!);
});
