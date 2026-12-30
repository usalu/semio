/** 🧪️ Exercises the exact native custody decoder against a portable synthetic Building capture. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { encodeCargoProvenanceV1 } from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts";
import { verifyCadNativeCaptureV1 } from "./verify-cad-native-capture.ts";
import components from "./cad-release-components.json" with { type: "json" };
import fixture from "./cad-native-capture.instances.json" with { type: "json" };

const generated = resolve(import.meta.dirname, "../🗑️generated");
mkdirSync(generated, { recursive: true });
const root = mkdtempSync(join(generated, "nw-"));
const component = components[fixture.componentId];
const manifest = join(root, component.owner, "📦️packages/🦀️rust/Cargo.toml");
const lock = join(root, component.owner, "../Cargo.lock");
const name = component.package.replaceAll("-", "_");
const artifact = join(root, "target", "wasm32-wasip2", "release", name + ".wasm");
const receiptPath = join(root, "receipt.json");
const capturePath = join(root, "capture.json");
const sha = bytes => createHash("sha256").update(bytes).digest("hex");
const raw = Buffer.from(fixture.rawHex, "hex");
const zero = "0".repeat(64);

try {
  mkdirSync(dirname(manifest), { recursive: true });
  mkdirSync(dirname(artifact), { recursive: true });
  const args = ["build", "--locked", "--target=wasm32-wasip2", "--manifest-path", relative(root, manifest), "-p", component.package, "--profile", "release"];
  for (const row of fixture.cases) {
    const changed = name => row.name === name;
    const rawBytes = changed("raw component header") ? Buffer.from("0061736d01000000", "hex") : raw;
    writeFileSync(artifact, changed("raw digest") ? Buffer.concat([rawBytes, Buffer.from([1])]) : rawBytes);
    writeFileSync(lock, changed("live lock") ? fixture.lock + "\n" : fixture.lock);
    const receipt = await encodeCargoProvenanceV1({
      version: 1, manifest, cwd: root, command: "cargo",
      args: changed("receipt target") ? args.map(word => word === "--target=wasm32-wasip2" ? "--target=wasm32-unknown-unknown" : word) : args,
      buildDirectory: join(root, "target"), builtAtMs: 1, observedAtMs: 2, status: changed("receipt exit") ? 101 : 0, cancelled: false,
      units: [{
        message: { package_id: component.package, manifest_path: manifest, target: { name, kind: ["cdylib"] } },
        observedAtMs: 2, depInfo: [], inputs: [],
        artifacts: [{ path: artifact, sha256: changed("raw component header") ? sha(rawBytes) : fixture.rawSha256 }],
      }],
      invocationInputs: [{ path: lock, sha256: changed("receipt lock") ? zero : fixture.lockSha256 }],
      buildScripts: [], buildResources: [], compilerResourceRoot: null, compilerResources: [],
    });
    writeFileSync(receiptPath, receipt);
    writeFileSync(capturePath, JSON.stringify({
      schema: "semio.cargo.capture/v1", version: 1, sourceRoot: root,
      command: changed("capture locked flag") ? args.filter(word => word !== "--locked") : args,
      exit: { status: changed("capture exit") ? 101 : 0, signal: null, capacity: "none" },
      observation: { version: 1, units: 1, buildScripts: 0 },
      receipt: { path: changed("repository-relative receipt") ? "receipt.json" : receiptPath, sha256: changed("receipt digest") ? zero : sha(receipt) },
    }));
    const check = () => verifyCadNativeCaptureV1(root, capturePath, fixture.componentId, fixture.lockSha256);
    if (row.accepted) {
      const actual = await check();
      assert.equal(actual.artifact, artifact);
      assert.equal(actual.sha256, fixture.rawSha256);
      assert.equal(actual.lockSha256, fixture.lockSha256);
    } else await assert.rejects(check, { message: new RegExp(row.error) }, row.name);
  }
  console.log(`Verified ${fixture.cases.length} native CAD custody fixture cases`);
} finally {
  rmSync(root, { recursive: true, force: true });
}
