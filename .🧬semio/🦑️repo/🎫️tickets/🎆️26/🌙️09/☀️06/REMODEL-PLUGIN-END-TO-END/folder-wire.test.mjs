/** 🧪 Shared native wire vectors and malformed-receipt checks for the ticket-local codec. */
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import assert from "node:assert/strict";
import { encodeFolderRequest, decodeFolderReply } from "./folder-wire.mjs";

const fixture = "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/🛬️ingress/🧪️tests/🧫️fixtures/📬️folder-load-wire/🔣️.json";
const law = JSON.parse(await readFile(fixture, "utf8"));
const fromHex = value => new Uint8Array(Buffer.from(value, "hex"));
const requestOf = row => ({ ...row, key: { ...row.key, activation: BigInt(row.key.activation), lifetime: BigInt(row.key.lifetime), sequence: BigInt(row.key.sequence) }, ...(row.action === "begin" ? { extent: row.extent ?? 6, sha256: fromHex(row.sha256 ?? "00".repeat(32)), document: row.document ?? "d", schema: row.schema ?? "s" } : {}), ...(row.action === "page" ? { bytes: row.bytes ? fromHex(row.bytes) : new Uint8Array(row.length) } : {}) });

test("matches the native Rust request and receipt corpus", () => {
  for (const row of law.requests) assert.deepEqual(encodeFolderRequest(requestOf(row)), fromHex(row.wireHex), row.name);
  for (const row of law.replies) {
    const actual = decodeFolderReply(requestOf(row), fromHex(row.wireHex));
    assert.equal(actual.kind, row.reply, row.name);
    if (row.reply === "admitted") assert.deepEqual(actual, { kind: "admitted", activation: BigInt(row.activation), lifetime: BigInt(row.lifetime) });
    if (row.reply === "received") assert.equal(actual.through, row.through);
  }
});

test("rejects malformed, stale, oversized and out-of-frontier responses", () => {
  const row = law.replies.find(row => row.reply === "received"), request = requestOf(row), wire = fromHex(row.wireHex);
  for (const invalid of [wire.subarray(0, wire.length - 1), Uint8Array.from([...wire, 0]), Uint8Array.from(wire, (byte, index) => index === 8 ? byte + 1 : byte), Uint8Array.from(wire, (byte, index) => index === 36 ? 3 : byte), Uint8Array.from(wire, (byte, index) => index === 38 ? 0 : byte)]) assert.throws(() => decodeFolderReply(request, invalid));
  assert.throws(() => encodeFolderRequest({ ...request, bytes: new Uint8Array(4097) }));
  assert.throws(() => encodeFolderRequest({ ...request, action: "toString" }));
  assert.throws(() => encodeFolderRequest({ ...request, key: { ...request.key, lifetime: 0n } }));
  const begin = requestOf(law.requests[0]);
  for (const document of ["", "a\n", "\ud800", "a".repeat(513)]) assert.throws(() => encodeFolderRequest({ ...begin, document }));
  assert.throws(() => encodeFolderRequest({ ...begin, key: { ...begin.key, sequence: 1n << 62n } }));
});
