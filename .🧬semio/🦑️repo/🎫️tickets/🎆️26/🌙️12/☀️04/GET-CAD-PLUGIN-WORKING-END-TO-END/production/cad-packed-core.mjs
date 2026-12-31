import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { lstat } from "node:fs/promises";
import { join } from "node:path";
import { pipeline } from "node:stream/promises";
import { createGunzip } from "node:zlib";

const digest = /^[a-f0-9]{64}$/u;
const wasmHeader = Buffer.from([0, 97, 115, 109, 1, 0, 0, 0]);

/** 📦️ Verifies the raw CAD runtime identity through either packed transport. */
export async function verifyPackedCadCore(root, manifest, receipt, expected) {
  assert.match(manifest.release, /^[a-f0-9]{12}$/u);
  const prefix = `/r/${manifest.release}/`;
  const raw = prefix + "🔌️plugin-modules/📐️cad/semio_hub_cad_component.core.wasm";
  const packed = raw + ".gz.bin";
  const decoded = row => decodeURIComponent(row.path);
  const split = manifest.files.filter(row => [raw, packed].includes(decoded(row)));
  const direct = (receipt?.files ?? []).filter(row => [raw, packed].includes("/" + row.path));
  assert.equal(split.length + direct.length, 1, "The release must publish one CAD core");
  const row = split[0] ?? direct[0];
  const encoded = (split.length ? decoded(row) : "/" + row.path) === packed;
  assert.ok(Number.isSafeInteger(row.bytes) && row.bytes > 0 && digest.test(row.sha256), "Invalid CAD core byte identity");

  const payloads = [];
  if (split.length) {
    assert.equal(row.load ?? (encoded ? null : "startup"), "startup", "The CAD core must load at startup");
    assert.equal(row.type, encoded ? "application/octet-stream" : "application/wasm");
    assert.equal(row.encoding, encoded ? "identity" : undefined);
    assert.ok(Array.isArray(row.parts) && row.parts.length > 0);
    const paths = new Set();
    for (const part of row.parts) {
      const path = decoded(part);
      assert.ok(path.startsWith(prefix), "Packed CAD part is outside the release");
      const sha256 = /^semio-parts\/([a-f0-9]{64})\.gzpart$/u.exec(path.slice(prefix.length))?.[1];
      assert.ok(sha256 && !paths.has(path) && Number.isSafeInteger(part.bytes) && part.bytes > 0, "Invalid CAD part identity");
      paths.add(path);
      payloads.push({ path, bytes: part.bytes, sha256 });
    }
  } else {
    assert.equal(receipt.release, manifest.release, "The receipt selects a different release");
    assert.ok(encoded, "An unsplit CAD core must use the encoded release route");
    payloads.push({ path: packed, bytes: row.bytes, sha256: row.sha256 });
  }

  const transport = createHash("sha256");
  let transported = 0;
  async function* readPayloads() {
    for (const part of payloads) {
      const file = join(root, part.path.slice(1));
      const info = await lstat(file);
      assert.ok(info.isFile() && info.size === part.bytes, `Invalid packed payload size: ${part.path}`);
      const partHash = createHash("sha256");
      let size = 0;
      for await (const chunk of createReadStream(file)) {
        size += chunk.length;
        assert.ok(size <= part.bytes, `Packed payload grew: ${part.path}`);
        partHash.update(chunk);
        transport.update(chunk);
        transported += chunk.length;
        yield chunk;
      }
      assert.equal(size, part.bytes);
      assert.equal(partHash.digest("hex"), part.sha256, `Wrong packed payload digest: ${part.path}`);
    }
  }
  const whole = createHash("sha256");
  let header = Buffer.alloc(0);
  let bytes = 0;
  await pipeline(readPayloads(), createGunzip(), async chunks => {
    for await (const chunk of chunks) {
      if (header.length < wasmHeader.length) {
        header = Buffer.concat([header, chunk.subarray(0, wasmHeader.length - header.length)]);
      }
      whole.update(chunk);
      bytes += chunk.length;
      assert.ok(Number.isSafeInteger(bytes) && (encoded || bytes <= row.bytes), "Unexpected decompressed CAD size");
    }
  });
  assert.deepEqual(header, wasmHeader, "The decoded CAD core must be a Wasm module");
  const sha256 = whole.digest("hex");
  assert.equal(encoded ? transported : bytes, row.bytes, "Packed CAD size differs");
  assert.equal(encoded ? transport.digest("hex") : sha256, row.sha256, "Packed CAD digest differs");
  if (expected !== undefined) assert.equal(sha256, expected, "The packed CAD core differs from the selected guest");
  return { sha256, payloads };
}
