const assert = require("node:assert/strict");
const { createHash } = require("node:crypto");
const { cpSync, existsSync, lstatSync, mkdtempSync, readFileSync, readdirSync, renameSync, rmSync, statSync } = require("node:fs");
const { join, relative, resolve } = require("node:path");

const [preview, staged, pages] = process.argv.slice(2).map((path) => resolve(path));
const destination = join(pages, "poc");
const digest = (file) => createHash("sha256").update(readFileSync(file)).digest("hex");

function inventory(root) {
  function walk(directory) {
    return readdirSync(directory).sort().flatMap((name) => {
      const file = join(directory, name);
      const info = lstatSync(file);
      assert(file.length <= 256, "The preview contains an overlong path.");
      if (info.isDirectory()) return walk(file);
      assert(info.isFile(), "The preview contains a link or other non-file.");
      return [{ path: relative(root, file), bytes: info.size, sha256: digest(file) }];
    });
  }
  return walk(root);
}

const listingName = "🔣️site.json";
const listing = JSON.parse(readFileSync(join(preview, listingName), "utf8"));
assert.equal(listing.build, "bcd54deaa928ee0b");
assert.equal(listing.trial, true);
assert.deepEqual(listing.availability, { generation3d: false, generation2d: false });
const source = inventory(preview);
const byName = new Map(source.map((row) => [row.path, row.bytes]));
for (const row of listing.files) assert.equal(byName.get(row.path), row.bytes, row.path);
assert(existsSync(join(pages, ".git")));
assert.equal(statSync(staged).dev, statSync(pages).dev, "The staging and Pages directories must share a filesystem.");
const rootFiles = ["index.html", listingName].map((name) => join(pages, name));
const existing = rootFiles.map(digest);

if (existsSync(destination)) {
  assert.deepEqual(inventory(destination), source, "The Pages checkout already has a different poc directory.");
} else {
  const temp = mkdtempSync(join(staged, "pp-"));
  const packageRoot = join(temp, "site");
  try {
    cpSync(preview, packageRoot, { recursive: true, force: false, errorOnExist: true });
    assert.deepEqual(inventory(packageRoot), source);
    assert(!existsSync(destination), "The Pages checkout acquired a poc directory while staging.");
    renameSync(packageRoot, destination);
  } finally {
    rmSync(temp, { recursive: true, force: true });
  }
}
assert.deepEqual(inventory(destination), source);
assert.deepEqual(rootFiles.map(digest), existing);
console.log(JSON.stringify({ destination, build: listing.build, files: source.length, bytes: source.reduce((sum, row) => sum + row.bytes, 0), rootFilesVerified: rootFiles.length }));
