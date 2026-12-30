import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { test } from "node:test";

const { verifyCarrier } = createRequire(import.meta.url)("./carrier-profile-check.cjs");
const owner = "semio-s-artifact-stdio-pdf-snapshot-carrier";
const crate = "semio_s_artifact_stdio_pdf_snapshot_carrier";
const sourceRoot = resolve("fixture");
const packageRoot = join(sourceRoot, "✏️s", "🔌️plugins", "🗄️stdio", "🗿️artifacts", "📖️pdf", "🏅️standards", "7️⃣1.7", "🪆️subsets", "🧱️base", "🧬️schema", "📸️snapshot", "🧬️carrier", "📦️packages", "🦀️rust");
const manifest = join(packageRoot, "Cargo.toml");
const entry = join(packageRoot, "🦀️.rs");
const artifactPath = join(sourceRoot, "target", "wasm32-wasip2", "debug", "deps", "lib" + crate + "-ad45.rlib");
const packageId = "path+file:///fixture#" + owner + "@0.1.0";
const observed = { opt_level: "s", debug_assertions: true, overflow_checks: true };
const unit = {
  id: 2, packageId, packageName: owner, name: crate, manifest, entry, platform: "wasm32-wasip2", kind: "library", operation: "build",
  compilerProfile: { ...observed, name: "dev", codegen_units: 16, lto: "thin" },
};
const component = { id: 1, dependencies: [{ unit: 2 }] };
const graph = { roots: [1], units: [component, unit] };
const capture = { sourceRoot, graph };
const message = { reason: "compiler-artifact", package_id: packageId, manifest_path: manifest, target: { name: crate, src_path: entry, kind: ["lib"] }, profile: observed, filenames: [artifactPath] };
const artifact = { path: 0, sha256: "a".repeat(64) };
const row = { message, artifacts: [artifact] };
const receipt = { strings: [artifactPath], units: [row] };

test("carrier profile binds exact graph to receipt", () => {
  assert.doesNotThrow(() => verifyCarrier(capture, receipt));
  for (const [units, diagnostic] of [
    [[component], /graph profile mismatch/u],
    [[component, unit, unit], /graph profile mismatch/u],
    [[component, { ...unit, compilerProfile: { ...unit.compilerProfile, codegen_units: 32 } }], /graph profile mismatch/u],
    [[component, { ...unit, manifest: undefined }], /graph identity mismatch/u],
    [[component, { ...unit, entry: resolve("other.rs") }], /graph identity mismatch/u],
    [[{ ...component, dependencies: [] }, unit], /not reachable/u],
  ]) {
    assert.throws(() => verifyCarrier({ ...capture, graph: { ...graph, units } }, receipt), diagnostic);
  }
  for (const units of [[], [row, row], [{ ...row, message: { ...message, filenames: [join(sourceRoot, "target", "debug", "lib.rlib")] } }]]) {
    assert.throws(() => verifyCarrier(capture, { ...receipt, units }), /receipt mismatch/u);
  }
  const rejectedArtifact = { ...row, artifacts: [{ ...artifact, sha256: "unbound" }] };
  assert.throws(() => verifyCarrier(capture, { ...receipt, units: [rejectedArtifact] }), /local artifact mismatch/u);
});
