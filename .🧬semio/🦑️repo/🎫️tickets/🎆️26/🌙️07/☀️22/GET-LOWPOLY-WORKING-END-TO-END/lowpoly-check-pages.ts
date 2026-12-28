/** 🔎️ Verifies the published site manifest against the files GitHub Pages will serve. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { lstat, readFile, readdir } from "node:fs/promises";
import { isAbsolute, resolve, sep } from "node:path";
import { Readable } from "node:stream";
import { createGunzip } from "node:zlib";

const [directory = ".", ...options] = process.argv.slice(2);
const flags = options.filter(option => option.startsWith("--"));
const positional = options.filter(option => !option.startsWith("--"));
const digestFlag = (name: string) => flags.find(option => option.startsWith(name + "="))?.slice(name.length + 1);
assert(positional.length <= 1, "Expected at most one CNAME value");
assert(flags.every(flag => flag === "--surface-only" || ["--surface-sha256=", "--guest-sha256="].some(prefix => flag.startsWith(prefix))), "Unknown site verification flag");
assert.equal(new Set(flags.map(flag => flag.split("=")[0])).size, flags.length, "Repeated site verification flag");
const [expectedDomain] = positional;
const root = resolve(directory);
assert((await lstat(root)).isDirectory(), "Site root must be a directory");
const manifest = JSON.parse(await readFile(resolve(root, ".semio-site.json"), "utf8")) as {
  version: number;
  files: { path: string; bytes: number; sha256: string }[];
};
assert.equal(manifest.version, 1);
const published = new Map<string, { bytes: number; sha256: string }>();
let totalBytes = 0;
for (const entry of manifest.files) {
  const relative = entry.path;
  assert(relative && !isAbsolute(relative) && !relative.includes("\\") && relative.split("/").every(part => part && part !== ".." && part !== "."), relative);
  const target = resolve(root, relative);
  assert(target.startsWith(root + sep), relative);
  assert(!published.has(relative), "Repeated file " + relative);
  published.set(relative, entry);
}

const rootMetadata = new Set([".semio-site.json", ...(expectedDomain ? [".git", "CNAME", "README.md"] : [])]);
async function verifyPublishedTree(folder = ""): Promise<void> {
  for (const entry of await readdir(resolve(root, folder), { withFileTypes: true })) {
    const path = folder ? `${folder}/${entry.name}` : entry.name;
    assert(entry.isFile() || entry.isDirectory(), "A site entry is a link or special file: " + path);
    if (!folder && rootMetadata.has(entry.name)) continue;
    if (entry.isDirectory()) await verifyPublishedTree(path);
    else assert(published.has(path), "A published file is outside the site receipt: " + path);
  }
}
await verifyPublishedTree();

for (const [relative, entry] of published) {
  const target = resolve(root, relative);
  const stat = await lstat(target);
  assert(stat.isFile(), relative);
  assert.equal(stat.size, entry.bytes, relative);
  const digest = createHash("sha256");
  for await (const chunk of createReadStream(target)) digest.update(chunk);
  assert.equal(digest.digest("hex"), entry.sha256, relative);
  totalBytes += stat.size;
}
for (const page of [".nojekyll", "index.html", "404.html"]) assert(published.has(page), page);
const guestDirectory = "🔌️plugin-modules/💠️lowpoly/";
const isGuestCore = (path: string) => path.startsWith(guestDirectory) && path.endsWith(".core.wasm");
const packed = JSON.parse(await readFile(resolve(root, "🧾️packed.json"), "utf8")) as {
  schema: string;
  files: { path: string; bytes: number; sha256: string; encoding: string; encodedBytes: number; parts: { path: string; bytes: number; sha256: string }[] }[];
};
assert.equal(packed.schema, "semio.web.packed-files/v1");
assert(published.has("🧾️packed.json"), "The packed index is outside the site receipt");
const coreFiles = [...published.keys()].filter(isGuestCore);
const packedCores = packed.files.filter(file => isGuestCore(file.path));
assert(coreFiles.length + packedCores.length > 0, "The Lowpoly WebAssembly core is missing");
const expectedGuest = digestFlag("--guest-sha256");
if (expectedGuest !== undefined) {
  assert(/^[a-f0-9]{64}$/u.test(expectedGuest), "Lowpoly guest SHA-256 must be lowercase hex");
  const cores = [...coreFiles.map(path => published.get(path)!), ...packedCores];
  assert.equal(cores.length, 1, "The pinned Lowpoly guest must have one primary core");
  assert.equal(cores[0]!.sha256, expectedGuest, "The guest differs from the verified Lowpoly release artifact");
}

async function verifyCore(stream: AsyncIterable<Buffer>, bytes: number, sha256: string) {
  const digest = createHash("sha256");
  let size = 0;
  let header = Buffer.alloc(0);
  for await (const chunk of stream) {
    if (header.length < 8) header = Buffer.concat([header, chunk.subarray(0, 8 - header.length)]);
    size += chunk.length;
    digest.update(chunk);
  }
  assert.deepEqual([...header], [0, 97, 115, 109, 1, 0, 0, 0], "Invalid core WebAssembly header");
  assert.equal(size, bytes, "WebAssembly size");
  assert.equal(digest.digest("hex"), sha256, "WebAssembly digest");
}

for (const path of coreFiles) {
  const entry = published.get(path)!;
  await verifyCore(createReadStream(resolve(root, path)), entry.bytes, entry.sha256);
}
async function verifyPackedCore(file: (typeof packed.files)[number]) {
  assert.equal(file.encoding, "gzip");
  assert(file.parts.length > 0, file.path);
  let encodedBytes = 0;
  const seen = new Set<string>();
  for (const part of file.parts) {
    const entry = published.get(part.path);
    assert(entry, "Missing published component chunk " + part.path);
    assert(!seen.has(part.path), "Repeated component chunk " + part.path);
    seen.add(part.path);
    assert.equal(part.bytes, entry.bytes, part.path);
    assert.equal(part.sha256, entry.sha256, part.path);
    encodedBytes += part.bytes;
  }
  assert.equal(encodedBytes, file.encodedBytes, file.path);
  const input = Readable.from((async function* () {
    for (const part of file.parts) yield* createReadStream(resolve(root, part.path));
  })());
  const output = input.pipe(createGunzip());
  input.once("error", error => output.destroy(error));
  await verifyCore(output, file.bytes, file.sha256);
}

for (const file of packedCores) await verifyPackedCore(file);

const expectedEngineDigest = digestFlag("--surface-sha256");
const surfaceOnly = flags.includes("--surface-only") || expectedEngineDigest !== undefined;
if (expectedEngineDigest !== undefined) assert(/^[a-f0-9]{64}$/u.test(expectedEngineDigest), "Surface engine SHA-256 must be lowercase hex");
if (surfaceOnly) {
  const enginePaths = [...published.keys(), ...packed.files.map(file => file.path)]
    .filter(path => /^🧶️bundles\/[^/]+\/⚙️engine(?:-[^/]+)?\.wasm$/u.test(path));
  assert.equal(enginePaths.length, 1, "Lowpoly needs exactly one renderer engine: " + enginePaths.join(", "));
  const engine = enginePaths[0]!;
  assert(engine.startsWith("🧶️bundles/🗺️surface/"), "Lowpoly must ship the Surface renderer");
  const direct = published.get(engine);
  const packedEngine = packed.files.find(file => file.path === engine);
  if (expectedEngineDigest !== undefined) {
    assert.equal((direct ?? packedEngine)?.sha256, expectedEngineDigest, "The Surface engine differs from the verified release artifact");
  }
  if (direct) await verifyCore(createReadStream(resolve(root, engine)), direct.bytes, direct.sha256);
  if (packedEngine) await verifyPackedCore(packedEngine);
  console.log("Verified Surface renderer " + engine);
}

if (expectedDomain) assert.equal((await readFile(resolve(root, "CNAME"), "utf8")).trim(), expectedDomain);
console.log("Verified " + published.size + " files and " + totalBytes + " bytes");
