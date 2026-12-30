import { expect, test } from "bun:test";
import Ajv from "ajv";
import { blake3 } from "@noble/hashes/blake3.js";
import * as crc32c from "crc-32/crc32c";
import { encodeDocumentArchiveBytes, decodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import { beyondStorageV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🧱️readable/🟦️.ts";
import { createStorageLimitV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧱️storage-limit/🟦️.ts";
import fileLaw from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🗂️file/🧪️tests/🧫️fixtures/🔣️.json";
import editLaw from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🧵️edit/🧪️tests/🧫️fixtures/🔣️.json";
import fixture from "./readable-history-content.fixture.json";
import schema from "./readable-history-content.schema.json";

const marker = Buffer.from(fixture.text, "utf8");
const u32 = (n: number) => { const out = Buffer.alloc(4); out.writeUInt32LE(n >>> 0); return out; };
const leb = (n: number) => { const out = []; do { const b = n % 128; n = Math.floor(n / 128); out.push(b | (n ? 128 : 0)); } while (n); return Buffer.from(out); };
const frame = (kind: number, flags: number, payload: Uint8Array) => {
  const body = Buffer.concat([Buffer.from([kind, flags]), Buffer.from(payload)]), head = leb(body.length);
  return Buffer.concat([head, body, u32(crc32c.buf(body)), u32(head.length + body.length + 8)]);
};
const header = Buffer.from(fileLaw.headerHex, "hex");
const original = Buffer.from(editLaw.edits[0]!.wireHex, "hex");
const edit = Buffer.concat([original.subarray(0, -3), leb(marker.length), marker]);
const makeHistory = (payload: Uint8Array) => {
  const records = [...fileLaw.records.slice(0, 2).map(row => frame(row.kind, row.flags, Buffer.from(row.payloadHex, "hex"))), frame(4, 2, payload)];
  const hashes = records.map(record => Buffer.from(blake3(record)));
  const chain = blake3(Buffer.concat([Buffer.from(blake3(header)), ...hashes]));
  const commit = Buffer.alloc(64); commit.writeBigUInt64LE(1n, 0); commit.writeBigUInt64LE(BigInt(records.reduce((n, record) => n + record.length, 0)), 16); commit.writeUInt32LE(records.length, 24); commit.set(chain, 32);
  return { records, chain, commit, history: Buffer.concat([header, ...records, frame(12, 2, commit)]) };
};
const { records, chain, commit, history } = makeHistory(edit);
const archive = encodeDocumentArchiveBytes({ parent_pack: Uint8Array.of(7), parent_spr: history, members: [] });

test("the owner fixture has canonical archive, SPR frame checksums and commit chain", () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  expect(header.readUInt32LE(20)).toBe(crc32c.buf(header.subarray(0, 20)) >>> 0);
  expect(original.subarray(-3).toString("hex")).toBe("02aabb");
  expect(Buffer.from(decodeDocumentArchiveBytes(archive).parent_spr)).toEqual(history);
  expect(edit.includes(marker)).toBe(true);
  expect(Buffer.from(chain)).toEqual(commit.subarray(32, 64));
  let at = 32;
  for (const [index, expected] of [...records, frame(12, 2, commit)].entries()) {
    let length = 0, shift = 0, byte: number;
    do { byte = history[at++]!; length += (byte & 127) * 2 ** shift; shift += 7; } while (byte & 128);
    const body = history.subarray(at, at + length), storedCrc = history.readUInt32LE(at + length), back = history.readUInt32LE(at + length + 4);
    expect(storedCrc).toBe(crc32c.buf(body) >>> 0); expect(back).toBe(expected.length);
    expect(body[0]).toBe(index === 0 ? 3 : index === 1 ? 1 : index === 2 ? 4 : 12);
    at += length + 8;
  }
  expect(at).toBe(history.length);
});

test("operation payload text is not an operation identity or an over-limit edit", () => {
  expect(beyondStorageV1(archive)).toBe(fixture.expectedBeyond);
});

test("ordinary content does not latch the program in the over-limit state", () => {
  const limit = createStorageLimitV1(), program = { pluginId: "fixture" };
  const harmless = encodeDocumentArchiveBytes({ parent_pack: Uint8Array.of(7), parent_spr: makeHistory(original).history, members: [] });
  expect(beyondStorageV1(harmless)).toBe(false);
  expect([limit.storable(program, 1, archive, "document"), limit.storable(program, 1, harmless, "document"), limit.snapshot().reached]).toEqual([true, true, false]);
});
