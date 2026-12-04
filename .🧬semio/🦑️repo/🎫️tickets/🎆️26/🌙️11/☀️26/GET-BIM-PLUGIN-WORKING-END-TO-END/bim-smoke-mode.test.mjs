import { test } from "node:test";
import assert from "node:assert/strict";
import { viewerOnlyMode } from "./bim-smoke-mode.mjs";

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
