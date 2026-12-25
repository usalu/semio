import { expect, test } from "vitest";
import { interpolateRgb } from "d3-interpolate";
import fixture from "./🔣️.json" with { type: "json" };
import { terrainLegend } from "../🟦️.tsx";

test("every mode reads its values in words and numbers in the chosen language", () => {
  for (const row of fixture.cases) {
    const legend = terrainLegend(JSON.stringify({ ...fixture.scene, displayMode: row.mode }), row.locale)!;
    expect(legend.title).toBe(row.title);
    expect(legend.entries.length).toBe(row.entries);
    expect([legend.entries[0]!.text, legend.entries.at(-1)!.text]).toEqual([row.first, row.last]);
  }
});

test("elevation swatches follow the ramp a third-party interpolator reproduces", () => {
  const legend = terrainLegend(JSON.stringify(fixture.scene), "en")!;
  const reference = interpolateRgb("#000000", "#ffffff");
  expect(legend.entries.map((entry) => entry.colour)).toEqual([0, 0.25, 0.5, 0.75, 1].map((step) => reference(step)));
});

test("the hillshade note names the window's sun", () => {
  const note = (scene: object) => terrainLegend(JSON.stringify({ ...fixture.scene, displayMode: "hillshade", ...scene }), "en")!.note;
  expect(note({ sunAzimuthDegrees: 90, sunAltitudeDegrees: 10 })).toBe("Sun azimuth 90°, sun altitude 10°");
  expect(note({})).toBe("Sun azimuth 315°, sun altitude 45°");
  expect(terrainLegend(JSON.stringify({ ...fixture.scene, displayMode: "hillshade", sunAzimuthDegrees: 90 }), "de")!.note).toBe("Sonnenazimut 90°, Sonnenhöhe 45°");
});

test("a payload without a readable scene has no legend", () => {
  expect(terrainLegend(undefined, "en")).toBeNull();
  expect(terrainLegend("{", "en")).toBeNull();
});
