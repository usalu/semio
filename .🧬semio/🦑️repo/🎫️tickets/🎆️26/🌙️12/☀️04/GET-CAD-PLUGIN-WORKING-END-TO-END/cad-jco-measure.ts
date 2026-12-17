import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { Readable } from "node:stream";
import { pathToFileURL } from "node:url";
import { createDeflateRaw } from "node:zlib";

const [checkout, actorScript, componentFile] = process.argv.slice(2);
assert(checkout && actorScript && componentFile);
const tool = checkout + "/node_modules/@bytecodealliance/jco";
const version = JSON.parse(await readFile(tool + "/package.json", "utf8")).version;
assert.equal(version, "1.39.0");
const { browserActorInterfaces, browserActorAsyncImports } = await import(pathToFileURL(actorScript).href);
const { generate } = await import(pathToFileURL(tool + "/dist/browser.js").href);
const component = await readFile(componentFile);
assert.equal(component.byteLength, 308_292_427);
assert.equal(createHash("sha256").update(component).digest("hex"), "f79192f7b6b9b891353222a999e4680dd3ff6cb70520f19637cb713b9861715b");

const started = performance.now();
console.log(JSON.stringify({ phase: "generate", version, inputBytes: component.byteLength, residentBytes: process.memoryUsage().rss }));
const generated = await generate(component, {
  name: "browser-actor",
  instantiation: { tag: "async" },
  noNodejsCompat: true,
  base64Cutoff: 0,
  map: browserActorInterfaces.map((name: string) => [name, name]),
  asyncMode: { tag: "jspi", val: { imports: browserActorAsyncImports, exports: [] } },
  noTypescript: false,
  tlaCompat: false,
  validLiftingOptimization: false,
  tracing: false,
  noNamespacedExports: false,
  multiMemory: false,
  bindgenEnableWasmExnref: false,
  strict: false,
  asmjs: false,
});
component.fill(0);
const files = [...generated.files].filter(([name]) => !name.endsWith(".d.ts"));
assert(files.length >= 2 && files.length <= 65);
assert(new Set(generated.imports).size === generated.imports.length);
assert(generated.imports.every((name: string) => browserActorInterfaces.includes(name)));
const source = files.filter(([name]) => name === "browser-actor.js");
assert(source.length === 1);
const sourceBytes = source[0][1].byteLength;
assert(sourceBytes <= 8 * 1024 ** 2);
console.log(JSON.stringify({ phase: "compress", sourceBytes, residentBytes: process.memoryUsage().rss }));

let rawCoreBytes = 0;
let encodedCoreBytes = 0;
for (const [name, file] of files) {
  if (name === "browser-actor.js") continue;
  assert(/^browser-actor\.core\d*\.wasm$/u.test(name));
  rawCoreBytes += file.byteLength;
  const reader = Readable.from((function* () {
    for (let offset = 0; offset < file.byteLength; offset += 1024 ** 2) {
      yield file.subarray(offset, offset + 1024 ** 2);
    }
  })());
  let compressedBytes = 0;
  for await (const chunk of reader.pipe(createDeflateRaw({ level: 9 }))) {
    compressedBytes += chunk.byteLength;
  }
  encodedCoreBytes += 4 * Math.ceil(compressedBytes / 3);
}
assert(rawCoreBytes <= 1024 ** 3);
console.log(JSON.stringify({
  phase: "measured",
  elapsedMs: Math.round(performance.now() - started),
  residentBytes: process.memoryUsage().rss,
  sourceBytes,
  rawCoreBytes,
  encodedCoreBytes,
  remainingBeforeWrapperBytes: 64 * 1024 ** 2 - sourceBytes - encodedCoreBytes,
  importInterfaces: generated.imports,
}));
