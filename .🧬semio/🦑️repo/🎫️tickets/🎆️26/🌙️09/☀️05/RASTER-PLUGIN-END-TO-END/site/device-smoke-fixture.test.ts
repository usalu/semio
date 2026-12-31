import { expect, test } from "bun:test";
import fixture from "./device-smoke-fixture.json" with { type: "json" };

test("device smoke describes distinct positive touch viewports and expectations", () => {
  expect(fixture.cases.map(row => row.locale)).toEqual(["en-US", "en-US", "de-DE"]);
  for (const row of fixture.cases) {
    expect(row.viewport.width).toBeGreaterThan(0);
    expect(row.viewport.height).toBeGreaterThan(row.viewport.width);
    expect(row.deviceScaleFactor).toBeGreaterThan(0);
  }
  expect(fixture.retouchDevices).toEqual(fixture.cases.map(row => row.name));
  expect(fixture.timeoutMs).toBeGreaterThan(0);
  expect(fixture.layerKind).toBe("pixel");
  expect(Object.keys(fixture.labels["de-DE"])).toEqual(Object.keys(fixture.labels["en-US"]));
  for (const labels of Object.values(fixture.labels)) expect(Object.values(labels).every(Boolean)).toBe(true);
  expect(fixture.cases[2]?.viewport).toEqual(fixture.cases[0]?.viewport);
});
