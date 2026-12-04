import assert from "node:assert/strict";
import { stat } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { componentFileSha256 } from "./exact-component-input.mjs";

const raw = "G:/t/cwfg/target/wasm32-wasip2/prototype/semio_hub_wfc_component.wasm";
const previous = process.argv[3] ?? "325625c0ad71cf3bda7d7a35c497722a476d66571e66cc970f402c27399bf0a9";
assert.match(previous, /^[a-f0-9]{64}$/u);
const buildLeaf = process.argv[2] ?? "wfc-grid3d-app-completion-build.log";
assert.match(buildLeaf, /^[a-z0-9-]+[.]log$/u);
const buildLogUrl = new URL("./🗑️generated/" + buildLeaf, import.meta.url);
const emitter = "C:/t/desc/release/semio-plugin-describe.exe";
const emitterSha = "7dd7e90af4286ccfda6ef3b7897e9e50f2691eb4d1ff9d5f01ea363f62662714";
const deadline = performance.now() + 8 * 60 * 60 * 1000;

async function linkedComponent() {
  while (performance.now() < deadline) {
    const buildLog = Bun.file(buildLogUrl);
    if (await buildLog.exists()) {
      const header = await buildLog.slice(0, 2).bytes();
      const utf16 = header[0] === 255 && header[1] === 254;
      const start = Math.max(0, buildLog.size - 262144);
      const tail = new TextDecoder(utf16 ? "utf-16le" : "utf-8").decode(
        await buildLog.slice(utf16 ? start - (start % 2) : start).bytes(),
      );
      assert.ok(!/^error\[E\d{4}\]: |^error: (?:could not compile |cannot update the lock file |failed to (?:parse|resolve|download|load|read|run|select|build)|process didn't exit successfully:)|^could not compile /m.test(tail), "The current WFC build reported a compiler error");
      if (/^\s*Finished .prototype. profile\b/m.test(tail)) {
        const before = await stat(raw, { bigint: true });
        const digest = await componentFileSha256(raw);
        const after = await stat(raw, { bigint: true });
        assert.equal(before.mtimeNs, after.mtimeNs, "The linked WFC component changed while hashing");
        assert.equal(before.size, after.size);
        assert.notEqual(digest, previous, "The current WFC build must produce a new component");
        return digest;
      }
    }
    await Bun.sleep(10000);
  }
  throw Error("No newly linked WFC component within the watch deadline");
}

const digest = await linkedComponent();
assert.equal(await componentFileSha256(emitter), emitterSha, "The pinned descriptor emitter changed");
const stage = "wfc-grid3d-" + digest.slice(0, 10);
const runner = fileURLToPath(new URL("./wfc-verified-browser-probe.mjs", import.meta.url));
const env = { ...process.env, WFC_DESCRIPTOR_EMITTER: emitter, WFC_DESCRIPTOR_EMITTER_SHA256: emitterSha };
async function verify(port, variant, name, existing = "", overrides = {}) {
  const job = Bun.spawn([process.execPath, runner, raw, digest, name, port, variant, existing, "authored"], {
    env: { ...env, ...overrides }, stdin: "ignore", stdout: "inherit", stderr: "inherit",
  });
  return job.exited;
}

const grid = await verify("6227", "grid3d", stage);
const artifact = Bun.file(new URL("./🗑️generated/" + stage + "/browser-artifact-evidence.json", import.meta.url));
assert.ok(await artifact.exists(), "Grid 3D must have a verified stage for the Bitmap replay");
const evidence = await artifact.json();
assert.equal(evidence.input.sha256, digest);
const shared = { WFC_PREVIEW_MODULE_STAGE: stage };
const geometryOracle = fileURLToPath(new URL("./wfc-grid3d-rendered-geometry-oracle.mjs", import.meta.url));
const rendered = fileURLToPath(new URL("./🗑️generated/" + stage + "-authored/authored-evidence.json", import.meta.url));
const [bitmap, grid2d, geometry] = await Promise.all([
  verify("6228", "bitmap", stage + "-bitmap", evidence.staged, shared),
  verify("6231", "grid2d", stage + "-grid2d", evidence.staged, { ...shared, WFC_AUTHORED_SWITCH_FOCUS: "1" }),
  grid === 0 ? Bun.spawn([process.execPath, geometryOracle, rendered], { stdout: "inherit", stderr: "inherit" }).exited : grid,
]);
assert.equal(grid, 0, "Grid 3D acceptance failed");
assert.equal(geometry, 0, "Grid 3D rendered tile rules failed");
assert.equal(bitmap, 0, "Bitmap acceptance failed");
assert.equal(grid2d, 0, "Grid 2D focus-change acceptance failed");
