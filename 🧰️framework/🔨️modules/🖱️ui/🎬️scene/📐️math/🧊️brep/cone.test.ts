import { expect, test } from "bun:test";
import { ConeGeometry, Vector3 } from "three";
import cone from "../../../../🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cone.json";
import { decodePayload } from "./🟦️.ts";

const decode = (value: unknown) => decodePayload(new TextEncoder().encode(JSON.stringify(value)));
test("certifies a complete cone and marks only its seam", () => {
  const payload = decode(cone);
  expect(payload.cone?.radius).toBeCloseTo(1, 12);
  expect(payload.cone?.height).toBeCloseTo(2, 12);
  expect(payload.cone?.frame.origin).toEqual([0, 0, 2]);
  expect(payload.edges.filter(edge => edge.periodicSeam).map(edge => edge.id)).toEqual(["4"]);
  const oracle = new ConeGeometry(1, 2, 64);
  oracle.computeBoundingBox();
  expect(oracle.boundingBox!.getSize(new Vector3()).toArray()).toEqual([2, 2, 2]);
});
test("an inconsistent cone pcurve cannot claim certification", () => {
  const bad = structuredClone(cone);
  bad.curves2[2]!.origin[0] = 4;
  const payload = decode(bad);
  expect(payload.cone).toBeUndefined();
  expect(payload.edges.every(edge => !edge.periodicSeam)).toBe(true);
});


test("refuses contradictory cone angle, cap placement and face sense", () => {
  const angle = structuredClone(cone); angle.surfaces[0]!.halfAngle = 0.3;
  const cap = structuredClone(cone); cap.surfaces[1]!.frame.origin[2] = 0.1;
  const flipped = structuredClone(cone); flipped.faces[0]!.flipped = true;
  for (const candidate of [angle, cap, flipped]) {
    const payload = decode(candidate);
    expect(payload.cone).toBeUndefined();
    expect(payload.edges.every(edge => !edge.periodicSeam)).toBe(true);
  }
});
