import assert from "node:assert/strict";

export function viewerOnlyMode(environment) {
  const value = environment.BIM_SMOKE_VIEWER_ONLY;
  assert.ok(value === undefined || value === "0" || value === "1", "BIM_SMOKE_VIEWER_ONLY must be 0 or 1");
  const viewerOnly = value === "1";
  assert.ok(!viewerOnly || !["BIM_SMOKE_EDIT_DEMO", "BIM_SMOKE_ARCHIVE", "BIM_SMOKE_VERIFY_CAMERA"].some(key => environment[key] === "1"), "Viewer-only mode cannot edit, archive, or verify the editor camera");
  return viewerOnly;
}
