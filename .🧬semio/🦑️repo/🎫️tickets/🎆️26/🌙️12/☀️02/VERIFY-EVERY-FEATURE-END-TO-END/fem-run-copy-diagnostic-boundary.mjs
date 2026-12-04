import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { fileURLToPath } from "node:url";

const [sha, raw] = process.argv.slice(2);
assert.match(sha ?? "", /^[0-9a-f]{64}$/u);
assert.match(raw ?? "", /^[0-9a-f]{64}$/u);
const route = "/renderer-modules/wgpu/semio-renderer-wgpu-component_bg.wasm";
const origin = "http://127.0.0.1:6135";
const staged = new URL("./🗑️generated/wgpu-diagnostic/semio-renderer-wgpu-component_bg.wasm", import.meta.url);

async function verifyRenderer() {
  const local = Bun.file(staged);
  const response = await fetch(origin + route, {signal: AbortSignal.timeout(90_000)});
  assert.equal(response.status, 200);
  assert.match(response.headers.get("content-type") ?? "", /^application\/wasm\b/u);
  assert.ok(response.body);
  const hash = createHash("sha256");
  let bytes = 0;
  for await (const chunk of response.body) {
    bytes += chunk.byteLength;
    hash.update(chunk);
  }
  assert.equal(bytes, local.size);
  assert.equal(hash.digest("hex"), sha);
  return bytes;
}

const bytes = await verifyRenderer();
const probe = fileURLToPath(new URL("./fem-wgpu-submit-probe.mjs", import.meta.url));
const child = Bun.spawn([process.execPath, probe, origin + "/?plugin=fem3d"], {
  stdout: "inherit",
  stderr: "inherit",
  env: {
    ...process.env,
    FEM_WGPU_RESULT_SUFFIX: "copy-unit-boundary-" + raw.slice(0, 12),
    FEM_WGPU_TEST_COPY_BYTES: "268463360",
    FEM_WGPU_TEST_TRACE_EXHAUSTION: "1",
    FEM_WGPU_LATENCY_DIAGNOSTICS: "1",
    FEM_WGPU_OBSERVE_MS: "360000",
  },
});
const status = await child.exited;
assert.equal(await verifyRenderer(), bytes);
console.log(JSON.stringify({raw, rendererSha256: sha, bytes, status, route: origin, observationMs: 360000}));
process.exitCode = status;
