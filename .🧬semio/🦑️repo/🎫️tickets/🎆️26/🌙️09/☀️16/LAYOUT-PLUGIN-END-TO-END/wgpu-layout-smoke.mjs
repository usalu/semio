/** 🧊️ Runs the existing WGPU large-sheet journey against an explicitly published Layout URL. */
import assert from "node:assert/strict";

const raw = process.env.SEMIO_PROBE_URL;
assert.ok(raw, "SEMIO_PROBE_URL must identify the published WGPU Layout server");
const target = new URL(raw);
assert.ok(["http:", "https:"].includes(target.protocol), "Expected an HTTP(S) server URL");
assert.equal(target.searchParams.get("plugin"), "layout", "The published server must select Layout");
assert.equal(target.searchParams.get("example"), "demo", "The large-sheet journey starts from Demo");
assert.ok(!process.argv.includes("--physical-interactions"), "This smoke uses the large-sheet journey");
if (!process.argv.includes("--large-sheet-preview")) process.argv.push("--large-sheet-preview");
process.env.SEMIO_PROBE_OUT ??= "wgpu-layout-smoke";
await import("./browser-journey.mjs");
