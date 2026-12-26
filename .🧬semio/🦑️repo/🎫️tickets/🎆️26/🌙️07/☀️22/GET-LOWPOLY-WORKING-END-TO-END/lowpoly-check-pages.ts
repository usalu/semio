/** 🔎️ Verifies the published site manifest against the files GitHub Pages will serve. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { lstat, readFile } from "node:fs/promises";
import { isAbsolute, resolve, sep } from "node:path";

const root = resolve(process.argv[2] ?? ".");
const manifest = JSON.parse(await readFile(resolve(root, ".semio-site.json"), "utf8")) as {
  version: number;
  files: { path: string; bytes: number; sha256: string }[];
};
assert.equal(manifest.version, 1);
const published = new Set<string>();
let totalBytes = 0;
for (const entry of manifest.files) {
  const relative = entry.path;
  assert(relative && !isAbsolute(relative) && !relative.includes("\\") && relative.split("/").every(part => part && part !== ".." && part !== "."), relative);
  const target = resolve(root, relative);
  assert(target.startsWith(root + sep), relative);
  assert(!published.has(relative), "Repeated file " + relative);
  published.add(relative);
  const stat = await lstat(target);
  assert(stat.isFile(), relative);
  assert.equal(stat.size, entry.bytes, relative);
  const digest = createHash("sha256");
  for await (const chunk of createReadStream(target)) digest.update(chunk);
  assert.equal(digest.digest("hex"), entry.sha256, relative);
  totalBytes += stat.size;
}
for (const page of [".nojekyll", "index.html", "404.html"]) assert(published.has(page), page);
const expectedDomain = process.argv[3];
if (expectedDomain) assert.equal((await readFile(resolve(root, "CNAME"), "utf8")).trim(), expectedDomain);
console.log("Verified " + published.size + " files and " + totalBytes + " bytes");
