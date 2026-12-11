import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import fixture from "./wgpu-frame-link-fixture.json";

const root = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/";
const preparation = readFileSync(root + "🧾️frame-build/📋️frame-preparation/🦀️.rs", "utf8");
const presentation = readFileSync(root + "🖥️frame-presentation/🎬️present-step-inner/🦀️.rs", "utf8");

test("frame-link fixture joins exact authorities and leaves incomplete frames pending", () => {
  const rows = fixture.records.map((line) => Object.fromEntries([...line.matchAll(/([a-z_]+)=([^ ]+)/g)].map((match) => [match[1], match[2]])));
  const complete = [];
  const incompleteFrames = [];
  for (const start of rows.filter((row) => row.stage === "start")) {
    const same = rows.filter((row) => row.frame === start.frame && row.scene === start.scene && row.preview === start.preview);
    const packet = same.find((row) => row.stage === "packet");
    const gpu = same.find((row) => row.stage === "gpu_complete");
    if (!packet || !gpu) { incompleteFrames.push(start.frame); continue; }
    complete.push({ frame: start.frame, scene: start.scene, preview: start.preview, prepareMs: Number(packet.time_ms) - Number(start.time_ms), packetToGpuMs: Number(gpu.time_ms) - Number(packet.time_ms) });
  }
  expect(complete).toEqual(fixture.complete);
  expect(incompleteFrames).toEqual(fixture.incompleteFrames);
});

test("production records are opt-in and emitted at owner boundaries", () => {
  expect(preparation).toContain("stage=start frame={} scene={} preview={} operation={} worker_generation={} time_ms={}");
  expect(preparation).toContain("stage=packet frame={} scene={} preview={} time_ms={}");
  expect(presentation).toContain("stage=gpu_complete frame={} scene={} preview={} time_ms={}");
  expect(preparation).toContain("runtime_diagnostics_enabled()");
  expect(presentation).toContain("runtime_diagnostics_enabled()");
  expect(presentation.indexOf("stage=gpu_complete")).toBeGreaterThan(presentation.indexOf("self.gpu.prepared_present_step(packet, gpu_cursor)"));
});
