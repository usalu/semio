import { expect, test } from "bun:test";
import { MeshBasicMaterial, Plane, Vector3 } from "three";
import cases from "./clipping-cases.json";
import { worldMaterialKeepsPoint } from "../✂️clipping.ts";

test("material clipping matches the three plane half-spaces", () => {
  const material = new MeshBasicMaterial({ clippingPlanes: [new Plane(new Vector3(1, 0, 0), 0), new Plane(new Vector3(0, 1, 0), 0)] });
  for (const row of cases) {
    const point = new Vector3(...row.point as [number, number, number]);
    material.clipIntersection = row.intersection;
    const outside = material.clippingPlanes!.map(plane => plane.distanceToPoint(point) < 0);
    expect(worldMaterialKeepsPoint(material, point)).toBe(row.kept);
    expect(row.kept).toBe(!(row.intersection ? outside.every(Boolean) : outside.some(Boolean)));
  }
  material.clippingPlanes = [];
  expect(worldMaterialKeepsPoint(material, new Vector3(-1, -1, 0))).toBe(true);
});
