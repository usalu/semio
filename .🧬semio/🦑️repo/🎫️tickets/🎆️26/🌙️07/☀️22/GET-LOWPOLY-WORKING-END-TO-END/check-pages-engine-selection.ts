/** 🗺️ Verifies the release engine pin on direct and packed site artifacts. */
import * as assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { dirname, join } from "node:path";
import { gzipSync } from "node:zlib";

const temporaryRoot = join(import.meta.dir, "🗑️generated");
await mkdir(temporaryRoot, { recursive: true });
const directory = await mkdtemp(join(temporaryRoot, "engine-"));
const publisherCheck = join(import.meta.dir, "lowpoly-check-pages.ts");
const surface = Bun.file(".cache/b/p/m/browser/release/wasm-packages/c31d3002bfa916304f57c297/framework_surface_bg.wasm");
const expected = "ff1900a3906f43cd467ff0b44515cfc024fdc58309d6ab2df93f9086b07ea918";
const digest = (data: Uint8Array) => createHash("sha256").update(data).digest("hex");
const engine = new Uint8Array(await surface.arrayBuffer());
assert.equal(digest(engine), expected);
const enginePath = "🧶️bundles/🗺️surface/⚙️engine-test.wasm";
const core = new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0]);

async function setup(name: string, compress: boolean) {
  const root = join(directory, name);
  const manifest: { path: string; bytes: number; sha256: string }[] = [];
  async function save(path: string, data: Uint8Array) {
    await mkdir(dirname(join(root, path)), { recursive: true });
    await Bun.write(join(root, path), data);
    const entry = { path, bytes: data.byteLength, sha256: digest(data) };
    manifest.push(entry);
    return entry;
  }
  for (const path of [".nojekyll", "index.html", "404.html"]) await save(path, new Uint8Array(0));
  await save("🔌️plugin-modules/💠️lowpoly/test.core.wasm", core);
  const files = [];
  if (compress) {
    const encoded = gzipSync(engine);
    const parts = [
      await save("part-0", encoded.subarray(0, 1717)),
      await save("part-1", encoded.subarray(1717)),
    ];
    files.push({ path: enginePath, bytes: engine.length, sha256: expected, encoding: "gzip", encodedBytes: encoded.length, parts });
  } else {
    await save(enginePath, engine);
  }
  await save("🧾️packed.json", new TextEncoder().encode(JSON.stringify({ schema: "semio.web.packed-files/v1", files })));
  await Bun.write(join(root, ".semio-site.json"), JSON.stringify({ version: 1, files: manifest }));
  return root;
}

try {
  for (const compress of [false, true]) {
    const root = await setup(compress ? "packed" : "direct", compress);
    const verify = (sha256: string) => Bun.spawnSync(
      ["repo", "tools", "exec", "--light", "bun", "--", publisherCheck, root, "--surface-sha256=" + sha256],
      { stdout: "pipe", stderr: "pipe" },
    );
    const good = verify(expected);
    assert.equal(good.exitCode, 0, good.stderr.toString());
    assert.match(good.stdout.toString(), /Verified Surface renderer/u);
    const stale = verify("a".repeat(64));
    assert.equal(stale.exitCode, 1);
    assert.match(stale.stderr.toString(), /differs from the verified release artifact/u);
  }
  console.log("The Surface pin accepts direct and packed copies and rejects a different release digest.");
} finally {
  await rm(directory, { recursive: true, force: true });
}
