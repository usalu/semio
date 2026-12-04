import assert from "node:assert/strict";
import { awaitFemBrowserPublication } from "./fem-await-browser-artifact.mjs";
import { fileURLToPath } from "node:url";

const [previous, rendererSha, rendererBytes, wait = "7200000"] = process.argv.slice(2);
const digest = /^[a-f0-9]{64}$/u;
assert.match(previous ?? "", digest);
assert.match(rendererSha ?? "", digest);
assert.ok(Number.isSafeInteger(Number(rendererBytes)) && Number(rendererBytes) > 0);
const interaction = fileURLToPath(new URL("./fem-wgpu-interaction.mjs", import.meta.url));
const published = await awaitFemBrowserPublication(previous, Number(wait));
const guest = published.receipt.wasmSha256;
const dimensions = [["3d", "http://127.0.0.1:6125"], ["2d", "http://127.0.0.1:6127"]];
assert.deepEqual(published.origins, dimensions.map(([, origin]) => origin));

const children = dimensions.map(([dimension, origin]) => {
  const child = Bun.spawn([process.execPath, interaction, origin + "/?plugin=fem" + dimension], {
    stdout: "inherit",
    stderr: "inherit",
    env: {
      ...process.env,
      FEM_WGPU_RUN: "fem-managed-issued-" + dimension + "-" + guest.slice(0, 12),
      FEM_WGPU_EXPECTED_GUEST_SHA256: guest,
      FEM_WGPU_EXPECTED_GUEST_CORE_SHA256: published.core.sha256,
      FEM_WGPU_EXPECTED_WASM_SHA256: rendererSha,
      FEM_WGPU_EXPECTED_WASM_BYTES: rendererBytes,
      FEM_WGPU_FRAME_TIMEOUT_MS: "450000",
      FEM_WGPU_EDIT_GUEST_TRACE: "1",
      FEM_WGPU_COMPARE_2D_PIXELS: dimension === "2d" ? "1" : "0",
      FEM_WGPU_KEYBOARD_CONTROL: "0",
      FEM_WGPU_SEMANTIC_ONLY: "0",
    },
  });
  return child.exited.then(exitCode => ({dimension, exitCode}));
});
const labels = await Promise.all(children);
console.log(JSON.stringify({guest, rendererSha, labels}));
if (labels.some(({exitCode}) => exitCode !== 0)) process.exitCode = 1;
