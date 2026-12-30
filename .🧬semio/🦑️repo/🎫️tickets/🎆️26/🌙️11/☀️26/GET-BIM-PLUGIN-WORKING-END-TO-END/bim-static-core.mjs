import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { Readable } from "node:stream";
import { pipeline } from "node:stream/promises";
import { createGunzip } from "node:zlib";

const hex = /^[a-f0-9]{64}$/u;
const partPath = /^\/semio-parts\/([a-f0-9]{64})\.gzpart$/u;
const safeCore = /^(?!\.)(?!.*(?:^|\/)\.\.?\/)[^?#\\]+\.core\d*\.wasm$/u;

/** 🛣️ Selects the actual packed or direct form without weakening the core digest check. */
export async function selectStaticCoreV1(moduleUrl, corePath, manifest, request = fetch) {
  assert.ok(safeCore.test(corePath) && !corePath.startsWith("/"), "Invalid transpile core");
  assert.equal(manifest.version, 1); assert.ok(Array.isArray(manifest.files));
  const candidates = [false, true].map(encoded => ({ encoded, url: new URL(corePath + (encoded ? ".gz.bin" : ""), moduleUrl) }));
  const matches = candidates.flatMap(candidate => manifest.files.filter(row => row.path === candidate.url.pathname).map(row => ({ ...candidate, row })));
  assert.ok(matches.length <= 1, "Duplicate static core entry");
  if (matches.length) return matches[0];
  const found = [];
  for (const candidate of candidates) {
    const response = await request(candidate.url, { method: "HEAD", signal: AbortSignal.timeout(10000), redirect: "error" });
    assert.ok(response.status === 200 || response.status === 404, "Static core probe failed");
    if (response.status === 200) found.push(candidate);
  }
  assert.equal(found.length, 1, "Exactly one static core representation required");
  return found[0];
}

/** 🧭️ Lists requests used by the selected packed browser core. */
export function staticCoreNetworkPathsV1(selected) {
  if (!selected.row) return [decodeURIComponent(selected.url.pathname)];
  assert.ok(Array.isArray(selected.row.parts) && selected.row.parts.length > 0 && selected.row.parts.length <= 4096);
  return selected.row.parts.map(part => { assert.ok(partPath.test(part.path), "Invalid static core part"); return part.path; });
}

/** 🗂️ Reads split-object metadata for the declared host format. */
export async function readStaticCoreManifestV1(moduleUrl, { compact = false, request = fetch } = {}) {
  if (compact) {
    const path = decodeURIComponent(new URL(moduleUrl).pathname);
    assert.match(path, /^\/🔌️plugin-modules\.[0-9a-f]{16}\/🏬️bim\/$/u, "Compact core must use the sealed BIM route");
    return { version: 1, files: [] };
  }
  const url = new URL("/semio-site.json", moduleUrl);
  const response = await request(url, { signal: AbortSignal.timeout(60000), redirect: "error" });
  assert.equal(response.status, 200, "Static core manifest: " + url);
  assert.ok(response.body);
  const chunks = [];
  let bytes = 0;
  for await (const chunk of response.body) {
    bytes += chunk.length;
    assert.ok(bytes <= 8 * 1024 * 1024, "Static manifest too large");
    chunks.push(chunk);
  }
  return JSON.parse(Buffer.concat(chunks).toString("utf8"));
}

/** 🔎️ Checks the exact uncompressed transpile core through its published representation. */
export async function verifyStaticCoreV1(moduleUrl, core, request = fetch, { compact = false } = {}) {
  assert.ok(Number.isSafeInteger(core.bytes) && core.bytes > 0 && hex.test(core.sha256), "Invalid transpile core");
  const get = async url => {
    const response = await request(url, { signal: AbortSignal.timeout(60000), redirect: "error" });
    assert.equal(response.status, 200, "Static core fetch: " + url); assert.ok(response.body); return response;
  };
  const manifest = await readStaticCoreManifestV1(moduleUrl, { compact, request });
  const selected = await selectStaticCoreV1(moduleUrl, core.path, manifest, request), row = selected.row;
  const maximum = core.bytes + 1024 * 1024;
  if (row) {
    assert.equal(row.type, selected.encoded ? "application/octet-stream" : "application/wasm");
    assert.equal(row.encoding, selected.encoded ? "identity" : undefined);
    assert.ok(Number.isSafeInteger(row.bytes) && row.bytes > 0 && row.bytes <= maximum && hex.test(row.sha256));
    staticCoreNetworkPathsV1(selected);
  }
  const chunks = async function* () {
    let total = 0;
    for (const part of row ? row.parts : [undefined]) {
      const match = part && partPath.exec(part.path), partHash = createHash("sha256"); let partBytes = 0;
      if (part) assert.ok(match && Number.isSafeInteger(part.bytes) && part.bytes > 0 && part.bytes <= 20 * 1024 * 1024, "Invalid static core part");
      const response = await get(part ? new URL(part.path, moduleUrl) : selected.url);
      for await (const chunk of response.body) {
        total += chunk.length; partBytes += chunk.length;
        assert.ok(total <= maximum && (!part || partBytes <= part.bytes), "Static core exceeds bounds");
        partHash.update(chunk); yield chunk;
      }
      if (part) { assert.equal(partBytes, part.bytes, "Static part size"); assert.equal(partHash.digest("hex"), match[1], "Static part digest"); }
    }
  };
  const checkRow = async function* (stream) {
    const hash = createHash("sha256"); let count = 0;
    for await (const chunk of stream) { count += chunk.length; assert.ok(count <= row.bytes, "Static encoded size"); hash.update(chunk); yield chunk; }
    assert.equal(count, row.bytes, "Static encoded size"); assert.equal(hash.digest("hex"), row.sha256, "Static encoded digest");
  };
  const hash = createHash("sha256"); let count = 0;
  const stages = [Readable.from(chunks())];
  if (row && !selected.encoded) stages.push(createGunzip());
  if (row) stages.push(checkRow);
  if (selected.encoded) stages.push(createGunzip());
  stages.push(async uncompressed => {
    for await (const chunk of uncompressed) { count += chunk.length; assert.ok(count <= core.bytes, "Static core exceeds transpile size"); hash.update(chunk); }
  });
  await pipeline(...stages);
  assert.equal(count, core.bytes, "Static core size"); assert.equal(hash.digest("hex"), core.sha256, "Static core digest");
}
