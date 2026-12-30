/** 📊️ Verifies which modules begin loading with the static entry, without relying on minified markers. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { gzipSync } from "node:zlib";

const [release, attribution] = process.argv.slice(2);
const chunks = JSON.parse(await readFile(attribution, "utf8"));
const html = await readFile(join(release, "index.html"), "utf8");
const script = html.match(/<script\b(?=[^>]*\bid="staffage-entry")[^>]*\bsrc="([^"]+)"/u);
assert(script, "Release HTML must name its entry script");
const entry = new URL(script[1], "https://staffage.example/").pathname.slice(1);
const byFile = new Map(chunks.map(chunk => [chunk.file, chunk]));
const staticChunks = new Set();
const queue = [decodeURI(entry)];
while (queue.length) {
  const file = queue.pop();
  if (staticChunks.has(file)) continue;
  const chunk = byFile.get(file);
  assert(chunk, `Missing attribution for ${file}`);
  staticChunks.add(file);
  queue.push(...chunk.imports);
}
const active = [...staticChunks].map(file => byFile.get(file));
const compressed = async file => gzipSync(await readFile(join(release, file)), { level: 9 }).length;
const initial = active.flatMap(chunk => chunk.modules).filter(module => module.rendered > 0);
const deferred = {
  desktop: "/🏠️overview/🖥️desktop/🟦️.tsx",
  phoneCatalog: "/🏠️overview/📱️catalog/🟦️.tsx",
  browse: "/🗃️browse/🟦️.tsx",
};
const boundaries = {};
for (const [name, path] of Object.entries(deferred)) {
  assert(!initial.some(module => module.id.endsWith(path)), `${name} became part of the static entry closure`);
  const owner = chunks.find(chunk => chunk.modules.some(module => module.rendered > 0 && module.id.endsWith(path)));
  assert(owner, `Release must include the ${name} surface`);
  boundaries[name] = { file: owner.file, gzipBytes: await compressed(owner.file) };
}
const leadingModules = initial.sort((a, b) => b.rendered - a.rendered).slice(0, 15).map(({ id, rendered }) => ({
  source: id.split("/semio/").at(-1),
  rendered,
}));
const earlyGzip = await Promise.all(active.map(chunk => compressed(chunk.file)));
console.log(JSON.stringify({ entry: decodeURI(entry), initialBytes: active.reduce((sum, chunk) => sum + chunk.bytes, 0), initialGzipBytes: earlyGzip.reduce((sum, bytes) => sum + bytes, 0), staticChunks: [...staticChunks], boundaries, leadingModules }, null, 2));
