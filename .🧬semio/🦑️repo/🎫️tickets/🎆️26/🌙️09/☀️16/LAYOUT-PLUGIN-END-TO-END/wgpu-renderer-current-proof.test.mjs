/** 🧪️ Exercises renderer receipt admission and stale or missing evidence. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdtempSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { verifyWgpuRendererObservation } from "./wgpu-renderer-current-proof.mjs";

const generated = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated");
mkdirSync(generated, { recursive: true });
const dir = mkdtempSync(join(generated, "wgpu-proof-"));
const hash = value => createHash("sha256").update(value).digest("hex");
const write = (path, value) => { mkdirSync(dirname(path), { recursive: true }); writeFileSync(path, value); };
try {
  const live = join(dir, "live"), cut = join(dir, "cut"), source = "renderer/src.rs";
  write(join(live, source), "current"); write(join(cut, source), "current");
  const raw = hash("raw"), wasm = join(dir, "semio-renderer-wgpu-component_bg.wasm"), glue = join(dir, "semio-renderer-wgpu-component.js");
  write(wasm, "wasm"); write(glue, "glue");
  const compilerPath = join(dir, "compiler.json");
  const compiler = { schema: "semio.cargo.provenance-receipt/v1", status: 0, cancelled: false, cwd: cut, manifest: join(cut, "Cargo.toml"), strings: [join(cut, source)], inputs: [[0, "file", hash("current")]], invocationInputs: [], units: [{ inputs: [0], artifacts: [{ sha256: raw }] }] };
  const compilerBytes = JSON.stringify(compiler); write(compilerPath, compilerBytes);
  const observation = { version: 1, kind: "wgpu-wasm", profile: "prototype", sourceCut: { root: cut, digest: hash("cut") }, manifest: compiler.manifest, compiler: { path: compilerPath, sha256: hash(compilerBytes) }, raw: { sha256: raw }, transformations: [{ kind: "wasm-bindgen", input: { sha256: raw }, outputs: [{ sha256: hash("wasm") }, { sha256: hash("glue") }] }], outputs: [{ path: wasm, sha256: hash("wasm") }, { path: glue, sha256: hash("glue") }] };
  const verify = value => verifyWgpuRendererObservation(value, live, cut, hash("wasm"), [source]);
  assert.equal(verify(observation).sources, 1);
  assert.throws(() => verify({ ...observation, sourceCut: undefined }), /source-cut/);
  assert.throws(() => verify({ ...observation, compiler: { ...observation.compiler, sha256: hash("other") } }), /receipt digest/);
  assert.throws(() => verifyWgpuRendererObservation(observation, live, cut, hash("wasm"), ["missing.rs"]), /required compiled source missing/);
  write(join(live, source), "stale"); assert.throws(() => verify(observation), /differs from current/);
  write(join(live, source), "current"); write(wasm, "different"); assert.throws(() => verify(observation), /published bytes/);
  console.log("WGPU current renderer proof: positive and five negative cases passed");
} finally { rmSync(dir, { recursive: true, force: true }); }
