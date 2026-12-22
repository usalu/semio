import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { existsSync, lstatSync, readFileSync, realpathSync, readdirSync, rmSync, statfsSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const mount = "/Users/ueli/.l/o/3f08/x/p-d3308c31/m";
const workspace = "/Users/ueli/Documents/semio";
const source = "/Users/ueli/.l/o/3f08/c/5969109759a3";
const buildDirectory = join(mount, "b/p");
const targetDirectory = join(mount, "t/p");
const profile = join(targetDirectory, "release");
const leaseDirectory = join(workspace, ".cache/b/l/m/data");
const lane = join(mount, "u/l/p5faf48");
const component = join(mount, "components/runs/wOBtCKp/w/0adbaf667ce3598a0b625520/component.wasm");
const paths = [".fingerprint", "build", "deps", "examples", "incremental", "libwasm_bindgen_cli.d", "libwasm_bindgen_cli.rlib", "libwasm_pack.d", "libwasm_pack.rlib", "wasm-bindgen-test-runner.d", "wasm-bindgen.d", "wasm-pack.d", "wasm2es6js.d"];
const locks = [".cargo-artifact-lock", ".cargo-build-lock", ".cargo-lock"];
const tools = ["wasm-pack", "wasm-bindgen", "wasm-bindgen-test-runner", "wasm2es6js"].map(name => join(mount, "cargo/home/bin", name));
const leaseModule = "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🔒️lease/🟦️.ts";
const { acquireCargoStoreLeaseV1 } = await import(pathToFileURL(join(source, leaseModule)).href);

const signal = AbortSignal.timeout(12000);
const build = await acquireCargoStoreLeaseV1({ directory: leaseDirectory, buildDirectory, mode: "exclusive", signal });
try {
  const target = await acquireCargoStoreLeaseV1({ directory: leaseDirectory, buildDirectory: targetDirectory, mode: "exclusive", signal });
  try {
    assert.equal(realpathSync(profile), profile);
    assert.deepEqual(JSON.parse(readFileSync(join(targetDirectory, ".cargo-store.json"), "utf8")), { version: 1, buildDirectory, targetDirectory });
    for (const dir of [mount, buildDirectory, targetDirectory, profile, lane]) {
      assert.equal(realpathSync(dir), dir);
      assert.equal(lstatSync(dir).dev, 16777259);
    }
    assert.equal(lstatSync(component).size, 339428735);
    assert.deepEqual(readdirSync(profile).sort(), [...paths, ...locks].sort());
    assert(paths.every(path => !lstatSync(join(profile, path)).isSymbolicLink()));
    assert(locks.every(path => lstatSync(join(profile, path)).isFile()));
    const fingerprints = () => tools.map(path => createHash("sha256").update(readFileSync(path)).digest("hex"));
    const beforeTools = fingerprints();
    const available = () => {
      const storage = statfsSync(mount, { bigint: true });
      return Number(storage.bavail * storage.bsize / 1048576n);
    };
    const before = available();
    const retire = process.argv.includes("--retire");
    if (retire && before < 4096) {
      for (const path of paths) rmSync(join(profile, path), { recursive: lstatSync(join(profile, path)).isDirectory() });
      assert.deepEqual(readdirSync(profile).sort(), locks.sort());
    }
    const after = available();
    assert.deepEqual(fingerprints(), beforeTools);
    assert(existsSync(lane) && existsSync(component));
    console.log(JSON.stringify({ operation: retire ? "retire-completed-tool-build-products" : "preview", beforeMiB: before, afterMiB: after, profile, preservedToolBinaries: tools.length, activeComponentBytes: lstatSync(component).size }));
  } finally {
    target.release();
  }
} finally {
  build.release();
}
