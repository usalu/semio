/** 🧾️ Compares every emitted early index against the authoritative catalog and head ownership. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile, readdir } from "node:fs/promises";
import { join } from "node:path";
import { gzipSync } from "node:zlib";

const [release, attribution, manifestPath] = process.argv.slice(2);
const [manifest, chunks, indexHtml, fallbackHtml, files] = await Promise.all([
  readFile(manifestPath, "utf8").then(JSON.parse),
  readFile(attribution, "utf8").then(JSON.parse),
  readFile(join(release, "index.html"), "utf8"),
  readFile(join(release, "404.html"), "utf8"),
  readdir(join(release, "assets")),
]);
const normalize = (text) => text.replaceAll("\\", "/").replaceAll("\uFE0F", "");
const byFolder = new Map(manifest.categories.map(({ folder, id }) => [normalize(folder), id]));
const expected = new Map(chunks.filter(({ facade }) => facade?.startsWith("\0staffage-head:")).map(({ facade, file }) => {
  const [folder, authoredId] = normalize(facade).split("/").slice(-3, -1);
  return [`${byFolder.get(folder)}/${authoredId.replace(/^[^a-z]+/u, "")}`, "/" + file];
}));
const reports = [];
for (const file of files.filter((name) => name.startsWith("staffage-model-heads-"))) {
  const category = file.match(/^staffage-model-heads-([a-z0-9-]+)-([a-f0-9]{16})\.json$/u);
  assert(category, file);
  const bytes = await readFile(join(release, "assets", file));
  assert.equal(createHash("sha256").update(bytes).digest("hex").slice(0, 16), category[2]);
  assert(indexHtml.includes(file) && fallbackHtml.includes(file), file);
  const loaded = Object.entries(JSON.parse(bytes.toString("utf8")));
  const existing = manifest.entries.filter((entry) => entry.category === category[1]);
  assert.deepEqual(loaded.map(([id]) => id).sort(), existing.map(({ id }) => id).sort(), category[1]);
  for (const [id, chunk] of loaded) {
    assert.equal(chunk, expected.get(`${category[1]}/${id}`), id);
    expected.delete(`${category[1]}/${id}`);
  }
  reports.push({ category: category[1], entries: loaded.length, gzipBytes: gzipSync(bytes).length });
}
assert.equal(expected.size, 0);
assert.equal(reports.reduce((sum, { entries }) => entries + sum, 0), manifest.entries.length);
console.log(JSON.stringify({ complete: true, reports }));
