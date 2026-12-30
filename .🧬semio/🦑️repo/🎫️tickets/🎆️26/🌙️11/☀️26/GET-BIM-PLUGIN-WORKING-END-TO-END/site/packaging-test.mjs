import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import path from "node:path";
import { selectedFiles, packagedPaths, assertPackagePaths } from "./packaging.mjs";
const { input, expected } = JSON.parse(await readFile(new URL("./packaging-vectors.json", import.meta.url)));
assert.deepEqual(selectedFiles(input), expected);
const plan = packagedPaths(input);
assert.ok(plan.includes("🖼️assets.0000000000000000/🖼️images/🧊️pattern-sphere.glb"));
assert.ok(plan.includes("🖼️assets.0000000000000000/🌱️metabolism/🔋️long/dynamic.glb"));
assert.ok(plan.includes("🔌️plugin-modules.0000000000000000/b/x.core.wasm.gz.bin"));
assert.ok(packagedPaths(["assets/entry-hash.js"]).includes("🧶️bundles.0000000000000000/entry-hash.js"));
assert.throws(() => packagedPaths(["assets/a.js", "🧶️bundles/a.js"]), /both/i);
assert.ok(!plan.some(name => name.includes(".semio-artifact.json")));
for (const flavor of [path.posix, path.win32]) {
  const prefix = flavor === path.win32 ? "C:\\" : "/";
  const suffix = "x".repeat(120), root = prefix + "r".repeat(256 - prefix.length - 1 - suffix.length);
  assert.doesNotThrow(() => assertPackagePaths([suffix], root, 256, flavor));
  assert.throws(() => assertPackagePaths([suffix + "x"], root, 256, flavor), /256/);
}
assert.throws(() => packagedPaths(["../outside.glb"]), /Invalid/);
assert.throws(() => packagedPaths(["a/CON.glb"]), /Invalid/);
console.log("PASS: dynamic GLBs retained, hashed/core paths and POSIX/Windows limits");
