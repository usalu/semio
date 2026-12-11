/** 🔭 Runs the focused WGPU Demo viewport journey against a published Layout URL. */
import assert from "node:assert/strict";

const raw = process.env.SEMIO_PROBE_URL;
assert.ok(raw, "SEMIO_PROBE_URL must identify the published WGPU Layout server");
const target = new URL(raw);
assert.ok(["http:", "https:"].includes(target.protocol), "Expected an HTTP(S) server URL");
assert.equal(target.searchParams.get("plugin"), "layout", "The published server must select Layout");
assert.equal(target.searchParams.get("example"), "demo", "The viewport smoke starts from Demo");
assert.ok(!process.argv.includes("--physical-interactions") && !process.argv.includes("--large-sheet-preview"), "Choose only the Demo viewport smoke");
if (!process.argv.includes("--demo-viewport")) process.argv.push("--demo-viewport");
process.env.SEMIO_PROBE_OUT ??= "wgpu-demo-viewport-smoke";
await import("./browser-journey.mjs");
