import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import Ajv from "ajv";
import { interpolateRgb } from "d3-interpolate";
import { interpolateViridis } from "d3-scale-chromatic";
import { Triangle, Vector3 } from "three";
import { TERRAIN_SUN, terrainColour, terrainColourRamp, terrainDisplayMode, terrainHillshade, terrainSun } from "../🟦️.ts";

/** 🧪️ Checks the shared fixture against three.js surface geometry, d3 colour interpolation and Ajv. */
export function testTerrainDisplayCatalog(): void {
  const here = fileURLToPath(new URL(".", import.meta.url));
  const read = (path: string) => JSON.parse(readFileSync(`${here}/${path}`, "utf8"));
  const fixture = read("🧫️fixtures/🔣️.json");
  const catalog = read("../🔣️.json");
  const validate = new Ajv({ strict: false }).compile(read("../🧬️schema/🔣️.json"));
  assert.equal(validate(catalog), true, JSON.stringify(validate.errors));

  const zenith = ((90 - TERRAIN_SUN.altitudeDegrees) * Math.PI) / 180;
  const sun = new Vector3().setFromSphericalCoords(1, zenith, (TERRAIN_SUN.azimuthDegrees * Math.PI) / 180);
  const metres = (fixture.bounds[2] - fixture.bounds[0]) / 2 * fixture.metresPerDegree;
  for (const surface of fixture.surfaces) {
    const normal = new Triangle(
      new Vector3(0, 0, 0),
      new Vector3(metres, 0, surface.eastStepMillimetres / 1000),
      new Vector3(0, metres, surface.northStepMillimetres / 1000),
    ).getNormal(new Vector3());
    const slope = (normal.angleTo(new Vector3(0, 0, 1)) * 180) / Math.PI;
    assert.ok(Math.abs(slope - surface.slopeDegrees) < 1e-3, `${surface.name} slope ${slope}`);
    if (surface.aspectDegrees !== null) {
      const aspect = ((Math.atan2(normal.x, normal.y) * 180) / Math.PI + 360) % 360;
      assert.ok(Math.abs(aspect - surface.aspectDegrees) < 1e-3, `${surface.name} aspect ${aspect}`);
    }
    const shade = Math.max(0, normal.dot(new Vector3(sun.x, sun.z, sun.y)));
    assert.ok(Math.abs(shade - surface.hillshade) < 1e-5, `${surface.name} hillshade ${shade}`);
  }

  for (const light of fixture.suns) {
    const surface = fixture.surfaces.find((entry: { name: string }) => entry.name === light.surface);
    const normal = new Triangle(
      new Vector3(0, 0, 0),
      new Vector3(metres, 0, surface.eastStepMillimetres / 1000),
      new Vector3(0, metres, surface.northStepMillimetres / 1000),
    ).getNormal(new Vector3());
    const towards = new Vector3().setFromSphericalCoords(1, ((90 - light.altitudeDegrees) * Math.PI) / 180, (light.azimuthDegrees * Math.PI) / 180);
    const reference = Math.max(0, normal.dot(new Vector3(towards.x, towards.z, towards.y)));
    const shade = terrainHillshade(normal.toArray(), terrainSun(light.azimuthDegrees, light.altitudeDegrees));
    assert.ok(Math.abs(reference - light.hillshade) < 1e-5, `${light.name} three.js ${reference}`);
    assert.ok(Math.abs(shade - light.hillshade) < 1e-5, `${light.name} hillshade ${shade}`);
  }
  assert.deepEqual(terrainSun(undefined, 91), TERRAIN_SUN);

  for (const row of fixture.colours) {
    assert.deepEqual([...terrainColour(terrainDisplayMode(row.mode), terrainColourRamp(row.ramp), row.uv[0], row.uv[1])], row.rgb, JSON.stringify(row));
  }
  const parse = (css: string): number[] => css.startsWith("#") ? [1, 3, 5].map((start) => Number.parseInt(css.slice(start, start + 2), 16)) : css.match(/\d+/g)!.map(Number);
  for (const ramp of catalog.ramps) {
    const offsets: number[] = ramp.stops.map(([at]: [number, string]) => at);
    const segments = ramp.stops.slice(1).map(([, to]: [number, string], index: number) => interpolateRgb(ramp.stops[index][1], to));
    for (let step = 0; step <= 100; step += 1) {
      const value = step / 100;
      const index = Math.max(0, offsets.findIndex((at) => at >= value) - 1);
      const expected = parse(segments[index]!((value - offsets[index]!) / (offsets[index + 1]! - offsets[index]!)));
      const actual = terrainColour("elevation", ramp, 0.5, value);
      actual.forEach((channel, axis) => assert.ok(Math.abs(channel - expected[axis]!) <= 1, `${ramp.id} at ${value}`));
      if (ramp.id !== "viridis") continue;
      const reference = parse(interpolateViridis(value));
      actual.forEach((channel, axis) => assert.ok(Math.abs(channel - reference[axis]!) <= 4, `viridis at ${value}: ${actual} against ${reference}`));
    }
  }
  console.log(`terrain-display surfaces=${fixture.surfaces.length} suns=${fixture.suns.length} colours=${fixture.colours.length} ramps=${catalog.ramps.length}`);
}

if (import.meta.main) testTerrainDisplayCatalog();
