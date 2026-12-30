/** 🧩️ Instantiates the exact published browser guest through its own JavaScript host ports. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { basename, dirname, join } from "node:path";
import { Readable, Transform } from "node:stream";
import { createGunzip } from "node:zlib";
import { pathToFileURL } from "node:url";

const [site, report, expected] = process.argv.slice(2);
let result;
try {
  const started = performance.now();
  const content = await readFile(join(site, ".semio-site.json"));
  assert.equal(createHash("sha256").update(content).digest("hex"), expected);
  const manifest = new Map(JSON.parse(content).files.map(row => [row.path, row]));
  const prefix = "🔌️plugin-modules/📏️layout";
  const moduleRoot = join(site, prefix);
  const factory = await import(pathToFileURL(join(moduleRoot, "semio_hub_layout_component.js")).href);
  const { createActorHost } = await import(pathToFileURL(join(moduleRoot, "🟨️.js")).href);
  const host = createActorHost(1, 1n);
  const cores = new Set();
  const instance = await factory.instantiate(async name => {
    const core = basename(name);
    assert.equal(name, core);
    assert.match(core, /^semio_hub_layout_component\.core(?:[23])?\.wasm\.gz\.bin$/u);
    const file = prefix + "/" + core;
    const hash = createHash("sha256");
    const tap = new Transform({ transform(chunk, _encoding, done) { hash.update(chunk); done(null, chunk); } });
    const data = createReadStream(join(site, file)).pipe(tap).pipe(createGunzip());
    const module = await WebAssembly.compileStreaming(new Response(Readable.toWeb(data), { headers: { "content-type": "application/wasm" } }));
    assert.equal(hash.digest("hex"), manifest.get(file).sha256);
    cores.add(core);
    return module;
  }, { ...host.__shortcutImports(factory.wasiImports), "./🟨️.js": host });
  const channel = await instance.reactor.channelVersion();
  assert.equal(channel, 28);
  assert.equal(cores.size, 3);
  assert.ok(instance.jobs && instance.checkpoint && instance.describe && instance.codec);
  const description = new Uint8Array(await instance.describe.describe());
  const descriptor = "🛂️.descriptor.semio";
  const packedDescriptor = await readFile(join(moduleRoot, descriptor));
  const digest = bytes => createHash("sha256").update(bytes).digest("hex");
  const descriptionHash = digest(description);
  assert.equal(digest(packedDescriptor), manifest.get(prefix + "/" + descriptor).sha256);
  assert.equal(descriptionHash, digest(packedDescriptor), "The running browser guest must describe the staged capabilities");
  result = { receipt: expected, channel, descriptor: descriptionHash, cores: [...cores].sort(), milliseconds: Math.round(performance.now() - started), v8: process.versions.v8 };
} catch (error) {
  result = { receipt: expected, error: String(error.stack ?? error).slice(0, 12000) };
}
await mkdir(dirname(report), { recursive: true });
await writeFile(report, JSON.stringify(result) + "\n", { flag: "wx" });
