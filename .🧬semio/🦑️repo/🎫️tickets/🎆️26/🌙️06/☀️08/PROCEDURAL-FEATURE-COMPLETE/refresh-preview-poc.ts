import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { cpSync, existsSync, lstatSync, mkdtempSync, readFileSync, readdirSync, realpathSync, rmSync } from "node:fs";
import { dirname, join, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { publishSite } from "../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/📤️publish/🟦️.ts";

const ownedBuild = "092ea801f1906400";
const generated = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated");
const installedProof = join(generated, "preview-trial-pinch-28");
const [pageFolder, candidate, verifiedBuild, mode] = process.argv.slice(2);
assert(pageFolder && candidate && verifiedBuild && (mode === "--check" || mode === "--install"));
const fresh = resolve(candidate);
assert.equal(dirname(fresh), generated);
assert.equal(realpathSync(fresh), fresh);
assert(/^[a-f0-9]{16}$/u.test(verifiedBuild) && verifiedBuild !== ownedBuild);
const pages = resolve(pageFolder);
assert(lstatSync(pages).isDirectory());
assert.equal(realpathSync(pages), pages);
assert(existsSync(join(pages, ".git")));
const destination = join(pages, "poc");
const listing = "🔣️site.json";
const hash = (file: string) => createHash("sha256").update(readFileSync(file)).digest("hex");

function inventory(root: string) {
  function walk(directory: string): Array<{ path: string; bytes: number; sha256: string }> {
    assert(lstatSync(directory).isDirectory());
    return readdirSync(directory).sort().flatMap(name => {
      const file = join(directory, name);
      assert(file.length <= 256);
      const info = lstatSync(file);
      if (info.isDirectory()) return walk(file);
      assert(info.isFile());
      return [{ path: relative(root, file).split(sep).join("/"), bytes: info.size, sha256: hash(file) }];
    });
  }
  return walk(root);
}

function checkArtifact(root: string, build: string) {
  const specification = JSON.parse(readFileSync(join(root, listing), "utf8"));
  assert.equal(specification.build, build);
  assert.equal(specification.trial, true);
  assert.deepEqual(specification.availability, { generation3d: false, generation2d: false });
  assert.equal(specification.components.length, 0);
  const files = inventory(root);
  const sizes = new Map(files.map(file => [file.path, file.bytes]));
  assert.equal(sizes.size, specification.files.length + 1);
  for (const file of specification.files) assert.equal(sizes.get(file.path), file.bytes, file.path);
  return files;
}

const prepared = checkArtifact(fresh, verifiedBuild);
const original = checkArtifact(installedProof, ownedBuild);
assert.deepEqual(inventory(destination), original, "The installed preview differs from the original verified build.");
const rootFiles = ["index.html", listing].map(path => join(pages, path));
const rootHashes = rootFiles.map(hash);
if (mode === "--install") {
  const staging = mkdtempSync(join(generated, "rf-"));
  const packageRoot = join(staging, "site");
  try {
    cpSync(fresh, packageRoot, { recursive: true, force: false, errorOnExist: true });
    assert.deepEqual(checkArtifact(packageRoot, verifiedBuild), prepared);
    assert.deepEqual(inventory(destination), original);
    assert.deepEqual(rootFiles.map(hash), rootHashes);
    publishSite(packageRoot, destination, { scratchRoot: generated });
    assert.deepEqual(inventory(destination), prepared);
    assert.deepEqual(rootFiles.map(hash), rootHashes);
  } finally {
    rmSync(staging, { recursive: true, force: true });
  }
}
console.log(JSON.stringify({ destination, mode, oldBuild: ownedBuild, build: verifiedBuild, files: prepared.length, bytes: prepared.reduce((sum, file) => sum + file.bytes, 0) }));
