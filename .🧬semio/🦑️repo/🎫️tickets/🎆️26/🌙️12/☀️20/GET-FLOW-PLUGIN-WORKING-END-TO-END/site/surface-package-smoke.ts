import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const expected = process.argv[2]?.toLowerCase();
assert.match(expected ?? "", /^[0-9a-f]{64}$/, "supply the verified published Surface WASM SHA-256");
const root = resolve(".cache/b/p/m/browser/release/wasm-packages/c31d3002bfa916304f57c297");
const paths = ["framework_surface.js", "framework_surface_bg.wasm", ".semio-artifact.json"].map(name => resolve(root, name));
const read = () => Promise.all(paths.map(path => Bun.file(path).arrayBuffer()));
const hash = (bytes: ArrayBuffer) => createHash("sha256").update(new Uint8Array(bytes)).digest("hex");
const before = await read();
const digests = before.map(hash);
assert.equal(digests[1], expected, "WASM must match the verified publication");
const receipt = JSON.parse(new TextDecoder().decode(before[2]));
assert.equal(receipt.version, 1);
assert.equal(receipt.owner, "🧰️framework/🔨️modules/🗺️surface/📦️packages/🦀️rust/Cargo.toml:wasm-package");
assert.ok(receipt.files.includes("framework_surface.js") && receipt.files.includes("framework_surface_bg.wasm"));
const bindings = await import(pathToFileURL(paths[0]!).href);
await bindings.default({ module_or_path: before[1] });
const session = new bindings.RasterSession();
try {
  session.setSize(400, 400, 1);
  session.setCamera(0, 0, 1);
  const beforeCamera = JSON.parse(session.cameraJson());
  session.wheelScreen(200, 200, -1);
  const afterCamera = JSON.parse(session.cameraJson());
  assert.equal(beforeCamera.zoom, 1);
  assert.ok(Number.isFinite(afterCamera.zoom) && afterCamera.zoom > beforeCamera.zoom, "centered negative wheel must zoom in");
  assert.deepEqual((await read()).map(hash), digests, "publication changed during the smoke");
  console.log(JSON.stringify({ owner: receipt.owner, wasmSha256: digests[1], jsSha256: digests[0], beforeCamera, afterCamera }));
} finally {
  session.free();
}
