/** 📏️ Compares byte custody in the released reader and the current reader on an exact compressed release part. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { basename, join } from "node:path";
import { runInNewContext } from "node:vm";

const [releasedBoot, routeRoot, partFile] = process.argv.slice(2);
assert.ok(releasedBoot && routeRoot && partFile);
const released = await readFile(releasedBoot, "utf8");
const policy = await readFile(join(routeRoot, "📐️policy/🟦️.ts"), "utf8");
const candidate = await readFile(join(routeRoot, "🛰️routes/🟦️.ts"), "utf8");
function readerDeclarations(source: string): string {
  const start = source.indexOf("function staticSitePartDigestV1(");
  const end = source.indexOf("async function cachedStaticSitePartV1(", start);
  assert.ok(start >= 0 && end > start);
  return source.slice(start, end).replace(/export $/u, "");
}
const transpiler = new Bun.Transpiler({ loader: "ts" });
const candidateDeclarations = transpiler.transformSync((policy + "\n" + readerDeclarations(candidate)).replaceAll("export ", ""));
const source = Bun.file(partFile);
const part = { path: "/semio-parts/" + basename(partFile), bytes: source.size };
const expected = basename(partFile, ".gzpart");

async function observe(declarations: string, label: string) {
  let arrayBufferCalls = 0, hashBytes = 0, declaredBytes = 0, constructorPieces = 0;
  let inputChunks = 0;
  class RecordedBlob extends Blob {
    constructor(parts: BlobPart[]) { super(parts); constructorPieces += parts.length; }
    arrayBuffer(): Promise<ArrayBuffer> { arrayBufferCalls++; return super.arrayBuffer(); }
  }
  const crypto = { subtle: { digest: (algorithm: string, bytes: ArrayBuffer) => {
    hashBytes += bytes.byteLength;
    return globalThis.crypto.subtle.digest(algorithm, bytes);
  } } };
  const read = runInNewContext(declarations + "\nreadStaticSitePartV1", { Blob: RecordedBlob, Uint8Array, crypto }) as
    (descriptor: typeof part, response: Response, progress: (bytes: number) => void, crypto: unknown, signal: AbortSignal) => Promise<Blob>;
  const body = await read(part, new Response(source.stream()), bytes => { declaredBytes += bytes; inputChunks++; }, crypto, new AbortController().signal);
  const result = { label, partBytes: part.bytes, inputChunks, constructorPieces, arrayBufferCalls, hashBytes };
  assert.equal(body.size, part.bytes);
  assert.equal(declaredBytes, part.bytes);
  assert.equal(hashBytes, part.bytes);
  const digest = createHash("sha256");
  for await (const chunk of body.stream()) digest.update(chunk);
  assert.equal(digest.digest("hex"), expected);
  return result;
}

const old = await observe(readerDeclarations(released), "released");
const next = await observe(candidateDeclarations, "candidate");
assert.ok(old.inputChunks > 1);
assert.equal(old.constructorPieces, old.inputChunks);
assert.equal(old.arrayBufferCalls, 1);
assert.equal(next.constructorPieces, 1);
assert.equal(next.arrayBufferCalls, 0);
console.log(JSON.stringify([old, next]));
