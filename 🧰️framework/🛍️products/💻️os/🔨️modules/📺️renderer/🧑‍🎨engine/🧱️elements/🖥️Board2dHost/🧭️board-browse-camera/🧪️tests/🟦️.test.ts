import { expect, test } from "bun:test";
import { Matrix3, Vector3 } from "three";
import { boardBrowseCameraV1 } from "../🟦️.ts";
import fixture from "./🔣️.json";

for (const row of fixture.cases) test(row.id, () => {
  const { camera, from, to, viewport, scale } = row;
  const transform = (pose: typeof camera) => new Matrix3().set(
    pose.zoom, 0, viewport.w / 2 - pose.x * pose.zoom,
    0, pose.zoom, viewport.h / 2 - pose.y * pose.zoom,
    0, 0, 1,
  );
  const world = new Vector3(from.x, from.y, 1).applyMatrix3(transform(camera).invert());
  const next = boardBrowseCameraV1(camera, from, to, viewport, scale);
  const projected = world.applyMatrix3(transform(next));
  expect(projected.x).toBeCloseTo(to.x, 8);
  expect(projected.y).toBeCloseTo(to.y, 8);
  expect(next.zoom).toBeCloseTo(row.zoom, 8);
});
