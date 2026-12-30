const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");

const {createHash} = require("node:crypto");
const {version, cases, contentCases} = require("./held-blob-presence-cases.json");
assert.equal(version, 1);
const root = fs.mkdtempSync(path.join(__dirname, "🗑️generated", "blob-presence-"));
try {
 for (const {digest, expectedBytes, fixture, status} of cases) {
  const shard = path.join(root, digest.slice(0, 2));
  const file = path.join(shard, digest);
  if (fixture.kind === "symlink-shard") fs.symlinkSync(fixture.target, shard);
  else if (fixture.kind !== "missing-shard") {
   fs.mkdirSync(shard);
   if (fixture.kind === "file") fs.writeFileSync(file, fixture.text);
   if (fixture.kind === "symlink") fs.symlinkSync(fixture.target, file);
   if (fixture.kind === "directory") fs.mkdirSync(file);
  }
  const parent = fs.lstatSync(shard, {throwIfNoEntry:false});
  const item = parent?.isDirectory() ? fs.lstatSync(file, {throwIfNoEntry:false}) : undefined;
  const observed = !parent ? "missing" : !parent.isDirectory() ? "unsafe" : !item ? "missing" :
   !item.isFile() ? "unsafe" : item.size === expectedBytes ? "present" : "size-mismatch";
  assert.equal(observed, status);
 }
 for (const {digest, text, expectedBytes, status} of contentCases) {
  const shard = path.join(root, digest.slice(0, 2));
  const file = path.join(shard, digest);
  if (text !== null) {
   fs.mkdirSync(shard, {recursive:true});
   fs.writeFileSync(file, text);
  }
  const stat = fs.lstatSync(file, {throwIfNoEntry:false});
  const observed = !stat ? "missing" : stat.size!==expectedBytes ? "size-mismatch" :
   createHash("sha256").update(fs.readFileSync(file)).digest("hex")===digest ? "verified" : "digest-mismatch";
  assert.equal(observed, status);
 }
 console.log(contentCases.length, "independent Node content vectors");
 console.log(cases.length, "independent Node metadata vectors");
} finally {
 fs.rmSync(root, {recursive:true, force:true});
}
