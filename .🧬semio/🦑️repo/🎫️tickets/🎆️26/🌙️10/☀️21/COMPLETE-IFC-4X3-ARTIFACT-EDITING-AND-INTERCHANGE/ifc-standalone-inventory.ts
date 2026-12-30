/** 📦 Captures the hash of the exact standalone Pages asset roster. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { lstat, readFile, readdir, realpath } from "node:fs/promises";
import { resolve, join } from "node:path";

const names = [".nojekyll", "404.html", "CNAME", "app.js", "edition-worker.js", "index.html", "loader.js", "wall.ifc"];
const sha256 = (bytes: Uint8Array | string) => createHash("sha256").update(bytes).digest("hex");

export async function inspectStandaloneIfcPages(candidate: string) {
  const root = resolve(candidate);
  assert.equal(await realpath(root), root);
  assert.deepEqual((await readdir(root)).sort(), names);
  const files = await Promise.all(names.map(async path => {
    const file = join(root, path);
    const stat = await lstat(file);
    assert.ok(stat.isFile() && file.length <= 256, path);
    const contents = await readFile(file);
    assert.equal(contents.length, stat.size, path);
    return { path, bytes: contents.length, sha256: sha256(contents) };
  }));
  const manifest = JSON.stringify({ version: 1, build: "ifc-proof-of-concept", files }, null, 2) + "\n";
  return { root, files, manifest, sha256: sha256(manifest), bytes: files.reduce((total, file) => total + file.bytes, 0) };
}

if (import.meta.main) {
  assert.ok(process.argv[2], "Provide an emitted standalone IFC directory");
  const asset = await inspectStandaloneIfcPages(process.argv[2]);
  console.log(JSON.stringify({ sha256: asset.sha256, files: asset.files.length, bytes: asset.bytes }));
}
