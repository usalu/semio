import { expect, test } from "bun:test";
import fixture from "./device-smoke-fixture.json" with { type: "json" };

test("device smoke describes distinct positive touch viewports and expectations", () => {
  expect(fixture.cases.map(row => row.name)).toEqual(["phone", "tablet"]);
  for (const row of fixture.cases) {
    expect(row.viewport.width).toBeGreaterThan(0);
    expect(row.viewport.height).toBeGreaterThan(row.viewport.width);
    expect(row.deviceScaleFactor).toBeGreaterThan(0);
  }
  expect(fixture.cases.filter(row=>row.name===fixture.retouchDevice)).toHaveLength(1);
  expect(fixture.timeoutMs).toBeGreaterThan(0);
  expect([fixture.editorRole, fixture.addLayer, fixture.layerKind].every(Boolean)).toBe(true);
});
