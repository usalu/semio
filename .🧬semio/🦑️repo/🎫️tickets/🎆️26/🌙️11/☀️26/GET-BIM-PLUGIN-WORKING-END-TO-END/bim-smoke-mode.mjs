import assert from "node:assert/strict";

export function viewerOnlyMode(environment) {
  const value = environment.BIM_SMOKE_VIEWER_ONLY;
  assert.ok(value === undefined || value === "0" || value === "1", "BIM_SMOKE_VIEWER_ONLY must be 0 or 1");
  const viewerOnly = value === "1";
  assert.ok(!viewerOnly || !["BIM_SMOKE_EDIT_DEMO", "BIM_SMOKE_ARCHIVE", "BIM_SMOKE_VERIFY_CAMERA"].some(key => environment[key] === "1"), "Viewer-only mode cannot edit, archive, or verify the editor camera");
  return viewerOnly;
}

export function houseFormatMode(environment, example) {
  const format = environment.BIM_SMOKE_HOUSE_FORMAT || undefined;
  assert.ok(!format || (example === "house" && ["ifc", "glb", "gbxml", "svg", "bcf", "pdf"].includes(format)), "Invalid isolated House export");
  return format;
}

export function wasmTierOptionsV1(options, environment, example, houseFormat, viewerOnly) {
  const tier = environment.BIM_SMOKE_WASM_TIER_UP;
  if (tier === undefined) return options;
  assert.equal(tier, "0", "BIM_SMOKE_WASM_TIER_UP only accepts the isolated diagnostic value 0");
  assert.ok(example === "house" && houseFormat === "gbxml" && !viewerOnly && environment.BIM_SMOKE_GBXML_GUARD === "1" && /^[0-9a-f]{64}$/i.test(environment.BIM_SMOKE_COMPONENT_SHA256 ?? ""), "The tier diagnostic requires guarded isolated House gbXML and a pinned component");
  assert.ok(!options.args.some(arg => arg === "--js-flags" || arg.startsWith("--js-flags=")), "The tier diagnostic cannot override existing JS flags");
  return { ...options, args: [...options.args, "--js-flags=--no-wasm-tier-up"] };
}
