/** 🔪️ The section presets of the shared fixture, checked against the world boxes three.js computes. */
import { describe, expect, test } from "bun:test";
import { Box3, Matrix4, Quaternion, Vector3 } from "three";
import fixture from "../🧫️fixtures/🔪️section-presets.json";

const NORMALS: Record<string, number[]> = { horizontal: [0, 0, 1], verticalX: [0, -1, 0], verticalY: [1, 0, 0] };

describe("shooting section presets", () => {
  for (const entry of fixture.cases) {
    test(entry.name, () => {
      const asset = entry.asset as { origin: number[]; orientation?: number[]; scale?: number[] };
      const matrix = new Matrix4().compose(new Vector3(...asset.origin), new Quaternion(...(asset.orientation ?? [0, 0, 0, 1])), new Vector3(...(asset.scale ?? [1, 1, 1])));
      const box = new Box3(new Vector3(...entry.local.slice(0, 3)), new Vector3(...entry.local.slice(3))).applyMatrix4(matrix);
      const world = [...box.min.toArray(), ...box.max.toArray()];
      world.forEach((value, index) => expect(value).toBeCloseTo(entry.world[index]!, 9));
      const origin = box.getCenter(new Vector3()).toArray();
      if (entry.preset === "horizontal") origin[2] = box.min.z + ((entry as { height?: number }).height ?? fixture.planHeight);
      origin.forEach((value, index) => expect(value).toBeCloseTo(entry.origin[index]!, 9));
      expect(entry.normal).toEqual(NORMALS[entry.preset]!);
    });
  }
});
