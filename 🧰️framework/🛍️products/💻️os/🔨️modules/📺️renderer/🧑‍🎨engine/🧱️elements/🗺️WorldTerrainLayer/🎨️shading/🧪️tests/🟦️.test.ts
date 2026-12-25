import { expect, test } from "vitest";
import { BufferAttribute, BufferGeometry, Vector3 } from "three";
import fixture from "./🔣️.json" with { type: "json" };
import { relightTerrainRamp } from "../🟦️.ts";

const tile = (normal: readonly number[]) => {
  const geometry = new BufferGeometry();
  geometry.setAttribute("normal", new BufferAttribute(new Float32Array(normal), 3));
  geometry.setAttribute("ramp-hillshade", new BufferAttribute(new Float32Array([0.5, -1]), 2));
  return geometry;
};

test("a new sun relights the hillshade coordinates from the unexaggerated normal", () => {
  for (const { id, exaggeration, normal, sun, hillshade } of fixture.relight) {
    const geometry = tile(normal);
    expect(relightTerrainRamp(geometry, exaggeration, sun), id).toBe(true);
    const ramp = geometry.getAttribute("ramp-hillshade") as BufferAttribute;
    expect(ramp.getX(0), id).toBe(0.5);
    expect(ramp.getY(0), id).toBeCloseTo(hillshade, 6);
    expect(ramp.version, id).toBe(1);
    const azimuth = (sun.azimuthDegrees * Math.PI) / 180;
    const altitude = (sun.altitudeDegrees * Math.PI) / 180;
    const light = new Vector3(Math.cos(altitude) * Math.sin(azimuth), Math.cos(altitude) * Math.cos(azimuth), Math.sin(altitude));
    const surface = new Vector3(normal[0]! / exaggeration, normal[1]! / exaggeration, normal[2]!).normalize();
    expect(ramp.getY(0), id).toBeCloseTo(Math.min(1, Math.max(0, surface.dot(light))), 6);
  }
});

test("a flattened tile asks for a new mesh", () => {
  expect(relightTerrainRamp(tile([0, 0, 1]), 0, { azimuthDegrees: 315, altitudeDegrees: 45 })).toBe(false);
});
