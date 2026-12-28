/** 📤️ Installs verified standalone IFC proof-of-concept bytes into a fresh Pages checkout. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { lstat, mkdir, open, readFile, readdir, realpath, rmdir, unlink } from "node:fs/promises";
import { join, resolve } from "node:path";
import { inspectIfcPagesCandidate } from "./ifc-pages-size.ts";

const [candidateArgument, checkoutArgument, previousDigest, candidateDigest] = process.argv.slice(2);
assert.ok(candidateArgument && checkoutArgument, "Pass the accepted proof-of-concept candidate and Pages checkout");
const { root: candidate } = await inspectIfcPagesCandidate(candidateArgument);
const checkout = resolve(checkoutArgument);
assert.equal(await realpath(checkout), checkout);
assert.notEqual(candidate, checkout);
const originalEntries = await readdir(checkout);
assert.ok(originalEntries.includes(".git"), "Pages checkout must have Git metadata");
const manifestName = ".ifc-poc.json";
const reserved = new Set([".git", "README.md", ".semio-site.json", manifestName]);
type File = { path: string; bytes: number; sha256: string };
type Previous = { target: string; data: Buffer };
const files: File[] = [];
const folders: string[] = [];
const digest = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");

/** 🧾️ Reads the exact, still-present bytes of an earlier owned prototype. */
async function previousPublication(): Promise<Previous[]> {
  if (previousDigest === undefined) {
    assert.ok(originalEntries.every(name => name === ".git" || name === "README.md"), "Pages checkout already contains published files");
    return [];
  }
  const receipt = join(checkout, manifestName);
  const receiptInfo = await lstat(receipt);
  assert.ok(receiptInfo.isFile() && !receiptInfo.isSymbolicLink());
  const data = await readFile(receipt);
  assert.equal(digest(data), previousDigest, "The installed prototype inventory changed");
  const manifest = JSON.parse(data.toString("utf8")) as { version: number; build: string; files: File[] };
  assert.equal(manifest.version, 1);
  assert.equal(manifest.build, "ifc-proof-of-concept");
  assert.ok(Array.isArray(manifest.files) && manifest.files.length > 0);
  assert.equal(new Set(manifest.files.map(file => file.path)).size, manifest.files.length);
  const previous: Previous[] = [];
  for (const file of manifest.files) {
    let target = checkout;
    const segments = file.path.split("/");
    for (const [index, segment] of segments.entries()) {
      assert.ok(segment && segment !== "." && segment !== ".." && !segment.includes("\\") && !reserved.has(segment));
      target = join(target, segment);
      const info = await lstat(target);
      assert.ok(!info.isSymbolicLink() && (index === segments.length - 1 ? info.isFile() : info.isDirectory()), target);
    }
    const bytes = await readFile(target);
    assert.equal(bytes.length, file.bytes, file.path);
    assert.equal(digest(bytes), file.sha256, file.path);
    previous.push({ target, data: bytes });
  }
  previous.push({ target: receipt, data });
  return previous;
}

async function inventory(directory: string, prefix: string): Promise<void> {
  for (const name of (await readdir(directory)).sort()) {
    assert.ok(!reserved.has(name) && !name.includes("\\"), `Reserved publication name ${name}`);
    const path = prefix ? `${prefix}/${name}` : name;
    const source = join(directory, name);
    const destination = join(checkout, path);
    assert.ok(source.length <= 256 && destination.length <= 256, `Publication path too long: ${path}`);
    const stat = await lstat(source);
    assert.ok(!stat.isSymbolicLink(), `Publication input is symbolic: ${path}`);
    if (stat.isDirectory()) {
      folders.push(path);
      await inventory(source, path);
    } else {
      assert.ok(stat.isFile(), `Publication input is not a regular file: ${path}`);
      const data = await readFile(source);
      assert.equal(data.length, stat.size, `Publication input changed: ${path}`);
      files.push({ path, bytes: data.length, sha256: digest(data) });
    }
  }
}

await inventory(candidate, "");
assert.equal((await readFile(join(candidate, "CNAME"), "utf8")).trim(), "ifc.semio-tech.com");
const manifest = JSON.stringify({ version: 1, build: "ifc-proof-of-concept", files }, null, 2) + "\n";
if (candidateDigest !== undefined) assert.equal(digest(Buffer.from(manifest)), candidateDigest, "The tested candidate inventory changed");
const previous = await previousPublication();
const removed: Previous[] = [];
const createdFolders: string[] = [];
const createdFiles: string[] = [];
async function writeOwnedFile(target: string, data: Uint8Array): Promise<void> {
  const file = await open(target, "wx");
  createdFiles.push(target);
  try { await file.writeFile(data); } finally { await file.close(); }
}
try {
  for (const file of previous) {
    assert.deepEqual(await readFile(file.target), file.data, "An owned file changed before replacement");
    await unlink(file.target);
    removed.push(file);
  }
  for (const folder of folders) {
    const target = join(checkout, folder);
    try {
      await mkdir(target);
      createdFolders.push(target);
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
      const info = await lstat(target);
      assert.ok(info.isDirectory() && !info.isSymbolicLink(), target);
    }
  }
  const entry = files.find(file => file.path === "index.html")!;
  for (const file of [...files.filter(file => file !== entry), entry]) {
    const target = join(checkout, file.path);
    const data = await readFile(join(candidate, file.path));
    assert.equal(digest(data), file.sha256, file.path);
    await writeOwnedFile(target, data);
    const copied = await readFile(target);
    assert.equal(copied.length, file.bytes, file.path);
    assert.equal(digest(copied), file.sha256, file.path);
  }
  const target = join(checkout, manifestName);
  await writeOwnedFile(target, Buffer.from(manifest));
  assert.equal(await readFile(target, "utf8"), manifest);
} catch (error) {
  const cleanup = [];
  for (const file of createdFiles.toReversed()) {
    try { await unlink(file); } catch (failure) { cleanup.push(failure); }
  }
  for (const folder of createdFolders.toReversed()) {
    try { await rmdir(folder); } catch (failure) { cleanup.push(failure); }
  }
  for (const file of removed) {
    try {
      const handle = await open(file.target, "wx");
      try { await handle.writeFile(file.data); } finally { await handle.close(); }
    } catch (failure) { cleanup.push(failure); }
  }
  if (cleanup.length) throw new AggregateError([error, ...cleanup], "Publication and rollback failed");
  throw error;
}

console.log(JSON.stringify({ checkout, files: files.length, manifestSha256: digest(Buffer.from(manifest)) }));
