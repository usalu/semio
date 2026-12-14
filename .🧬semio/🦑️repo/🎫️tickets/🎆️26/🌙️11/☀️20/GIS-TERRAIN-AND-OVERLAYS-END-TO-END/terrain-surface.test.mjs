import assert from "node:assert/strict";
import { test } from "node:test";
import { terrainSurface } from "./terrain-surface.mjs";

test("surface selection requires the actual Terrain app, role, and World3d owner", () => {
  const seen = [], page = { locator: selector => { seen.push(selector); return { filter: options => options }; } };
  for (const role of ["editor", "viewer"]) {
    terrainSurface(page, role);
    assert.deepEqual(seen.splice(0), [`[data-surface-app-id="s.gis.gisterrain@1/*#${role}"][data-surface-role="${role}"]`, ".semio-world-3d-host"]);
  }
  assert.throws(() => terrainSurface(page, "other"));
});
