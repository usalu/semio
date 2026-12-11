/** 🧾️ Binds a completed WGPU source-cut build to the current recorded Cargo inputs and published bytes. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { basename, isAbsolute, relative, resolve, sep } from "node:path";
import { fileSha256 } from "./layout-publication-proof.mjs";
import { verifyExactCurrentSources } from "./layout-exact-current-gate.mjs";

const digest = value => /^[a-f0-9]{64}$/.test(value ?? "");
const inside = (root, path) => { const name = relative(root, path); return name && name !== ".." && !name.startsWith(`..${sep}`) && !isAbsolute(name); };

export function verifyWgpuRendererObservation(observation, root, sourceRoot, rendererSha, required) {
  assert.equal(observation?.version, 1, "renderer observation version");
  assert.equal(observation.kind, "wgpu-wasm", "renderer observation kind");
  assert.equal(observation.profile, "prototype", "renderer observation profile");
  assert.ok(isAbsolute(sourceRoot) && resolve(observation.sourceCut?.root ?? "") === resolve(sourceRoot) && digest(observation.sourceCut?.digest), "renderer source-cut observation required");
  assert.ok(isAbsolute(observation.compiler?.path ?? "") && digest(observation.compiler?.sha256), "renderer compiler provenance receipt required");
  const compilerBytes = readFileSync(observation.compiler.path);
  assert.equal(createHash("sha256").update(compilerBytes).digest("hex"), observation.compiler.sha256, "renderer compiler receipt digest");
  const compiler = JSON.parse(compilerBytes);
  assert.equal(compiler.schema, "semio.cargo.provenance-receipt/v1");
  assert.equal(compiler.status, 0, "renderer Cargo completed successfully");
  assert.equal(compiler.cancelled, false, "renderer Cargo was not cancelled");
  assert.equal(resolve(compiler.cwd), resolve(sourceRoot), "renderer compiler source-cut root");
  assert.ok(isAbsolute(observation.manifest ?? "") && inside(sourceRoot, observation.manifest) && resolve(compiler.manifest) === resolve(observation.manifest), "renderer compiler manifest identity");
  assert.ok(Array.isArray(compiler.strings) && Array.isArray(compiler.inputs) && Array.isArray(compiler.units) && compiler.units.length > 0, "renderer compiler input and unit roster");
  const referenced = new Set(compiler.units.flatMap(unit => {
    assert.ok(Array.isArray(unit.inputs), "renderer compiler unit input references");
    return unit.inputs;
  }));
  for (const index of referenced) assert.ok(Number.isSafeInteger(index) && index >= 0 && index < compiler.inputs.length, "renderer compiler unit input index");
  const paths = new Map();
  for (const index of referenced) {
    const row = compiler.inputs[index];
    assert.ok(Array.isArray(row) && row.length === 3 && Number.isSafeInteger(row[0]) && row[0] >= 0 && row[0] < compiler.strings.length, "renderer compiler input row");
    const path = compiler.strings[row[0]];
    assert.ok(typeof path === "string" && isAbsolute(path), "renderer compiler input path");
    if (!inside(sourceRoot, path)) continue;
    assert.ok(row[1] === "file" || row[1] === null, "renderer source directory requires an independent current-tree verifier");
    assert.ok(row[1] === "file" ? digest(row[2]) : row[2] === null, "renderer source input digest");
    const name = relative(sourceRoot, path).split(sep).join("/");
    assert.ok(!paths.has(name) || paths.get(name) === row[2], "conflicting renderer source observations");
    paths.set(name, row[2]);
  }
  verifyExactCurrentSources([...paths], root, required);
  assert.ok(digest(observation.raw?.sha256), "renderer raw Cargo artifact digest");
  assert.ok(compiler.units.some(unit => Array.isArray(unit.artifacts) && unit.artifacts.some(item => item.sha256 === observation.raw.sha256 || item.stagedSha256 === observation.raw.sha256)), "renderer raw artifact belongs to the compiler receipt");
  assert.ok(Array.isArray(observation.outputs), "renderer published output roster");
  const wasm = observation.outputs.find(item => basename(item.path ?? "") === "semio-renderer-wgpu-component_bg.wasm");
  const glue = observation.outputs.find(item => basename(item.path ?? "") === "semio-renderer-wgpu-component.js");
  assert.ok(wasm && glue && digest(rendererSha) && wasm.sha256 === rendererSha && digest(glue.sha256), "renderer wasm and glue output receipts");
  assert.equal(fileSha256(wasm.path), wasm.sha256, "renderer Wasm published bytes");
  assert.equal(fileSha256(glue.path), glue.sha256, "renderer glue published bytes");
  return { sourceCut: observation.sourceCut.digest, sources: paths.size, wasm: wasm.sha256, glue: glue.sha256 };
}
