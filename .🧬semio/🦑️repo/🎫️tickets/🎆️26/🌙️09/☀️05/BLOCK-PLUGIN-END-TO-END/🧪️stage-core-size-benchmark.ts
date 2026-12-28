import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { basename, join } from "node:path";
import { packStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📦️pack/🟦️.ts";

const [candidate, work] = process.argv.slice(2);
assert.ok(candidate && work);
const manifest = JSON.parse(await readFile(join(candidate, "semio-site.json"), "utf8")) as { files: Array<{ path: string; sha256: string; bytes: number; encoding?: string; parts: Array<{ path: string; bytes: number }> }> };
const file = manifest.files.find(row => row.path.endsWith("/semio_hub_block_component.core.wasm.gz.bin"));
assert.ok(file?.encoding === "identity");
const buffers = await Promise.all(file.parts.map(async part => {
  const bytes = await readFile(join(candidate, decodeURIComponent(part.path)));
  assert.equal(bytes.length, part.bytes);
  return bytes;
}));
const core = Buffer.concat(buffers);
assert.equal(core.length, file.bytes);
assert.equal(createHash("sha256").update(core).digest("hex"), file.sha256);
const name = basename(file.path);
const source = join(work, "source");
await mkdir(source, { recursive: true });
await writeFile(join(source, name), core);
await writeFile(join(source, "index.html"), '<!doctype html><html lang="en"><head><title>Semio Core Test</title></head><body><script type="module" src="/probe.mjs"></script></body></html>');
await writeFile(join(source, "probe.mjs"), `const started = performance.now();
try {
  const compressed = await fetch("/${name}");
  if (!compressed.ok || !compressed.body) throw new Error("Missing core response");
  const input = compressed.body.pipeThrough(new DecompressionStream("gzip"));
  const wasm = await WebAssembly.compileStreaming(new Response(input, { headers: { "Content-Type": "application/wasm" } }));
  globalThis.semioCoreMeasurement = { compileMs: performance.now() - started, exports: WebAssembly.Module.exports(wasm).length };
} catch (error) { globalThis.semioCoreMeasurement = { error: String(error) }; }
`);
for (const size of [20, 8, 4]) {
  const packed = await packStaticSite({ source, out: join(work, String(size)), partBytes: size * 1024 * 1024 });
  assert.equal(packed.files.length, 1);
  assert.equal(packed.files[0]?.sha256, file.sha256);
  await writeFile(join(work, String(size), "measure.html"), '<!doctype html><html lang="en"><head><title>Semio Core Test</title></head><body><script type="module" src="/probe.mjs"></script></body></html>');
  console.log(`${size} MiB layout with ${packed.files[0]?.parts.length} verified parts`);
}
