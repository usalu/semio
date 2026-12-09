import { test } from "node:test";
import assert from "node:assert/strict";
import { houseFormatMode, viewerOnlyMode } from "./bim-smoke-mode.mjs";

test("full acceptance is the default", () => {
  assert.equal(viewerOnlyMode({}), false);
  assert.equal(viewerOnlyMode({ BIM_SMOKE_VIEWER_ONLY: "0", BIM_SMOKE_EDIT_DEMO: "1" }), false);
});

test("viewer-only mode rejects editor actions and invalid values", () => {
  assert.equal(viewerOnlyMode({ BIM_SMOKE_VIEWER_ONLY: "1" }), true);
  for (const key of ["BIM_SMOKE_EDIT_DEMO", "BIM_SMOKE_ARCHIVE", "BIM_SMOKE_VERIFY_CAMERA"]) {
    assert.throws(() => viewerOnlyMode({ BIM_SMOKE_VIEWER_ONLY: "1", [key]: "1" }));
  }
  assert.throws(() => viewerOnlyMode({ BIM_SMOKE_VIEWER_ONLY: "true" }));
});

test("isolated House accepts only the six named outputs", () => {
  assert.equal(houseFormatMode({}, "office"), undefined);
  for (const format of ["ifc", "glb", "gbxml", "svg", "bcf", "pdf"]) {
    assert.equal(houseFormatMode({ BIM_SMOKE_HOUSE_FORMAT: format }, "house"), format);
    assert.throws(() => houseFormatMode({ BIM_SMOKE_HOUSE_FORMAT: format }, "office"));
  }
  assert.throws(() => houseFormatMode({ BIM_SMOKE_HOUSE_FORMAT: "other" }, "house"));
});
