/** 🧪 Production folder wire seam against the exact shared Rust corpus. */
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import assert from "node:assert/strict";
import { pathToFileURL } from "node:url";
import { resolve } from "node:path";

const directory = "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/🛬️ingress/";
const law = JSON.parse(await readFile(directory + "🧪️tests/🧫️fixtures/📬️folder-load-wire/🔣️.json", "utf8"));
const codec = await import(pathToFileURL(resolve(directory + "📥️folder-load/🟦️.ts")));
const bytes = value => new Uint8Array(Buffer.from(value, "hex"));
const request = row => ({ key: { ...row.key, activation: BigInt(row.key.activation), lifetime: BigInt(row.key.lifetime), sequence: BigInt(row.key.sequence) }, action: row.action === "begin" ? { kind: "begin", seal: { bytes: row.extent ?? 6, sha256: bytes(row.sha256 ?? "00".repeat(32)) }, document: row.document ?? "d", schema: row.schema ?? "s" } : row.action === "page" ? { kind: "page", offset: row.offset, bytes: row.bytes ? bytes(row.bytes) : new Uint8Array(row.length) } : { kind: row.action } });

test("matches native folder request and reply vectors", () => {
  for (const row of law.requests) assert.deepEqual(codec.encodeFolderArchiveLoadRequestV1(request(row)), bytes(row.wireHex), row.name);
  for (const row of law.replies) {
    const wire = bytes(row.wireHex), reply = codec.decodeFolderArchiveLoadReplyV1(request(row), wire);
    assert.equal(codec.isFolderArchiveLoadReplyBytes(wire), true);
    assert.equal(reply.kind, row.reply, row.name);
    if (row.reply === "admitted") assert.deepEqual(reply, { kind: "admitted", activation: BigInt(row.activation), lifetime: BigInt(row.lifetime) });
    if (row.reply === "received") assert.equal(reply.through, row.through);
  }
});

test("refuses mismatched, truncated and out-of-frontier responses", () => {
  const row = law.replies.find(row => row.reply === "received"), input = request(row), wire = bytes(row.wireHex);
  for (const invalid of [wire.subarray(0, wire.length - 1), Uint8Array.from([...wire, 0]), Uint8Array.from(wire, (byte, index) => index === 8 ? byte + 1 : byte), Uint8Array.from(wire, (byte, index) => index === 36 ? 3 : byte), Uint8Array.from(wire, (byte, index) => index === 38 ? 0 : byte)]) assert.equal(codec.decodeFolderArchiveLoadReplyV1(input, invalid), null);
  assert.equal(codec.isFolderArchiveLoadReplyBytes(new Uint8Array([83, 69, 77])), false);
  assert.throws(() => codec.encodeFolderArchiveLoadRequestV1({ ...input, action: { ...input.action, bytes: new Uint8Array(4097) } }));
  const begin = request(law.requests[0]);
  for (const document of ["", "a\n", "\ud800", "a".repeat(513)]) assert.throws(() => codec.encodeFolderArchiveLoadRequestV1({ ...begin, action: { ...begin.action, document } }));
});
