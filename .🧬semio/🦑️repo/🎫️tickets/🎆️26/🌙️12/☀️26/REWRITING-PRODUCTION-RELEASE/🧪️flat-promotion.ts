/** 🗂️ Exercises pinned publication with the real flat Pages receipt in temporary checkouts. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { constants } from "node:fs";
import { appendFile, copyFile, mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";

const source = resolve(process.argv[2] ?? "/Users/ueli/Documents/rewrite.semio-tech.com");
const generated = join(import.meta.dirname, "🗑️generated");
const publisher = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts");
const { promoteSiteV1 } = await import(pathToFileURL(publisher).href);
const receiptName = ".semio-site.json";
const receipt = await readFile(join(source, receiptName));
const parsed = JSON.parse(receipt.toString("utf8"));
assert.equal(parsed.assetReleases, undefined);
const receiptSha256 = createHash("sha256").update(receipt).digest("hex");
const domain = await readFile(join(source, "CNAME"));
await mkdir(generated, { recursive: true });
const candidate = await mkdtemp(generated + sep);
const destination = await mkdtemp(generated + sep);
try {
  await Promise.all([writeFile(join(candidate, receiptName), receipt), writeFile(join(destination, "CNAME"), domain)]);
  for (const { path } of parsed.files) {
    const target = join(candidate, path);
    assert.ok(target.length <= 256, `Managed path exceeds 256 characters: ${path}`);
    await mkdir(dirname(target), { recursive: true });
    await copyFile(join(source, path), target, constants.COPYFILE_FICLONE);
  }
  const request = { candidate, destination, receiptSha256 };
  const dryRun = await promoteSiteV1({ ...request, dryRun: true });
  assert.equal(dryRun.written.length, parsed.files.length);
  await assert.rejects(readFile(join(destination, receiptName)), { code: "ENOENT" });
  const baseline = await promoteSiteV1({ ...request, destination: source, dryRun: true });
  assert.deepEqual(baseline.written, []);
  assert.deepEqual(baseline.removed, []);
  assert.equal(baseline.unchanged.length, parsed.files.length);
  assert.deepEqual(await readFile(join(source, receiptName)), receipt);
  const actual = await promoteSiteV1(request);
  assert.deepEqual(actual.files, dryRun.files);
  assert.deepEqual(await readFile(join(destination, receiptName)), receipt);
  assert.deepEqual(await readFile(join(destination, "CNAME")), domain);
  await appendFile(join(candidate, "index.html"), "\n");
  await assert.rejects(promoteSiteV1(request), /Candidate file digest changed/);
  assert.deepEqual(await readFile(join(destination, receiptName)), receipt);
  console.log(`Verified ${actual.files.length} files and ${actual.totalBytes} bytes from a pinned flat Pages receipt`);
} finally {
  await Promise.all([candidate, destination, `${destination}.publishing.lock`].map((path) => rm(path, { recursive: true, force: true })));
}
