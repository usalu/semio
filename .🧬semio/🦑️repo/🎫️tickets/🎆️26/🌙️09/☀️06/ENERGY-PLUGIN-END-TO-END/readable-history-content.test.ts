import { expect, test } from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {deflateRawSync} from "node:zlib";
import { blake3 } from "@noble/hashes/blake3.js";
import * as crc32c from "crc-32/crc32c";
import { encodeDocumentArchiveBytes, decodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import {createBrowserStoreV1, memoryRecordStoreV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🟦️.ts";
import {withBrowserCustodyV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🔒️custody/🟦️.ts";
import {createHistoryEditMeasurementV1, measureHistoryEditOperationsV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🧱️readable/🧵️edit-bound.ts";
import { beyondStorageForWriteV1, beyondStorageV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🧱️readable/🟦️.ts";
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
const makeHistory = (payload: Uint8Array, additionalFrames: readonly Uint8Array[] = [], headState?: Uint8Array) => {
  const records = [...fileLaw.records.slice(0, 2).map(row => frame(row.kind, row.flags, Buffer.from(row.payloadHex, "hex"))), ...additionalFrames, frame(4, 2, payload)];
  const chainHash = () => blake3(Buffer.concat([Buffer.from(blake3(header)), ...records.map(record => Buffer.from(blake3(record)))]));
  if (headState !== undefined) {
    const preamble = Buffer.alloc(81);
    preamble[0] = 1;
    preamble.writeBigUInt64LE(1n, 1);
    preamble.set(blake3(chainHash()), 17);
    preamble.set(blake3(headState), 49);
    records.push(frame(0x46, 0, Buffer.concat([preamble, headState])));
  }
  const chain = chainHash();
  const commit = Buffer.alloc(64); commit.writeBigUInt64LE(1n, 0); commit.writeBigUInt64LE(BigInt(records.reduce((n, record) => n + record.length, 0)), 16); commit.writeUInt32LE(records.length, 24); commit.set(chain, 32);
  return { records, chain, commit, history: Buffer.concat([header, ...records, frame(12, 2, commit)]) };
};
const { records, chain, commit, history } = makeHistory(edit);
const archive = encodeDocumentArchiveBytes({ parent_pack: Uint8Array.of(7), parent_spr: history, members: [] });
const overLimitEdit = Buffer.concat([original.subarray(0, -5), leb(65537), Buffer.alloc(65537 * 3, Buffer.of(2, 1, 1))]);
const overLimitArchive = encodeDocumentArchiveBytes({parent_pack: Uint8Array.of(7), parent_spr: makeHistory(overLimitEdit).history, members: []});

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

test("count limits follow the encoded forward and inverse operation vectors", () => {
  const operation = Buffer.of(2, 1, 1);
  const vectors = fixture.bounds.map(({forward, inverse}) => {
    const prefix = Buffer.from(original.subarray(0, -5));
    if (inverse) prefix[1] = prefix[1]! | 32;
    const tail = inverse ? Buffer.concat([leb(inverse), Buffer.alloc(inverse * operation.length, operation)]) : Buffer.alloc(0);
    return Buffer.concat([prefix, leb(forward), Buffer.alloc(forward * operation.length, operation), tail]);
  });
  const oracle = spawnSync("repo", ["tools", "exec", "--light", "python3", "--", "-I", "-c", `
import io, json, sys
def count(source):
    value = shift = 0
    while True:
        picked = source.read(1)[0]
        value |= (picked & 127) << shift
        if picked < 128: return value
        shift += 7
def field(source):
    return source.read(count(source))
def vector(source):
    operations = count(source)
    for _ in range(operations):
        assert source.read(1) == bytes([2])
        field(source)
    return operations
def exceeds(data):
    source = io.BytesIO(bytes.fromhex(data))
    assert source.read(1) == bytes([2])
    flags = source.read(1)[0]
    assert source.read(1) == bytes([0])
    field(source)
    assert source.read(1) == bytes([0])
    field(source)
    assert source.read(1) == bytes([0])
    values = [vector(source)]
    if flags & 32: values.append(vector(source))
    assert source.read() == b""
    return max(values) > 65536
print(json.dumps([exceeds(value) for value in json.load(sys.stdin)]))
`], {input: JSON.stringify(vectors.map(vector => vector.toString("hex"))), encoding: "utf8"});
  expect(oracle.status, oracle.stderr).toBe(0);
  expect(JSON.parse(oracle.stdout)).toEqual(fixture.bounds.map(item => item.refused));
  for (const [index, edit] of vectors.entries()) {
    const file = encodeDocumentArchiveBytes({parent_pack: Uint8Array.of(7), parent_spr: makeHistory(edit).history, members: []});
    expect(beyondStorageV1(file), JSON.stringify(fixture.bounds[index])).toBe(fixture.bounds[index]!.refused);
  }
});

test("an opaque sidecar does not turn typed operation content into an identity", () => {
  const withSidecar = Buffer.from(editLaw.edits[1]!.wireHex, "hex");
  const source = Buffer.from("03010203", "hex");
  const at = withSidecar.indexOf(source);
  expect(at).toBeGreaterThan(0);
  const bytes = Buffer.concat([withSidecar.subarray(0, at), leb(marker.length), marker, withSidecar.subarray(at + source.length)]);
  const file = encodeDocumentArchiveBytes({parent_pack: Uint8Array.of(7), parent_spr: makeHistory(bytes).history, members: []});
  expect(beyondStorageV1(file)).toBe(false);
});

test("a compressed frame preserves the measured limits of neighboring plain edits", () => {
  const neighbor = Buffer.from(original);
  neighbor[9] = "2".charCodeAt(0);
  const packed = frame(4, 3, Buffer.concat([leb(neighbor.length), deflateRawSync(neighbor)]));
  const ordinary = makeHistory(edit, [packed]).history;
  const limited = makeHistory(overLimitEdit, [packed]).history;
  for (const [history, refused] of [[ordinary, false], [limited, true]] as const) {
    const file = encodeDocumentArchiveBytes({parent_pack: Uint8Array.of(7), parent_spr: history, members: []});
    expect(beyondStorageV1(file)).toBe(refused);
  }
});

const locks = {request: async<T>(name: string, _options: LockOptions, run: LockGrantedCallback<T>) => await run({name, mode: "exclusive"} as Lock)} as Pick<LockManager, "request">;

test("archive creation and later saves preserve content and refuse an over-limit head atomically", async () => {
  const store = await createBrowserStoreV1(memoryRecordStoreV1());
  try {
    await withBrowserCustodyV1(locks, "history", async permit => {
      const {generation} = await store.reserveCustody("history", permit);
      const custody = {generation, permit};
      const create = (bytes: Uint8Array) => store.openReserved("history", "History", "s.energy", bytes, [], custody);
      await expect(create(overLimitArchive)).rejects.toMatchObject({reason: "failed"});
      expect(await store.committedRevision("history")).toBeNull();
      await create(archive);
      expect((await store.read("history"))?.bytes).toEqual(archive);
      const changed = encodeDocumentArchiveBytes({parent_pack: marker, parent_spr: history, members: []});
      expect(await store.write("history", changed, 1, {custody})).toEqual({ok: true, revision: 2});
      expect(await store.write("history", overLimitArchive, 2, {custody})).toEqual({ok: false, reason: "failed"});
      expect(await store.read("history")).toMatchObject({revision: 2, bytes: changed});
    });
  } finally { store.close(); }
});

test("an archive measures each owned member history at the native Pack boundary", () => {
  const ordinaryHistory = makeHistory(original).history;
  const pair = (pack: Uint8Array, spr: Uint8Array) => Buffer.concat([leb(pack.length), pack, spr]);
  const ordinary = pair(Uint8Array.of(7), ordinaryHistory);
  const documents = [
    [pair(marker, ordinaryHistory)],
    [pair(Uint8Array.of(7), history)],
    [ordinary, pair(Uint8Array.of(7), makeHistory(overLimitEdit).history)],
    [Buffer.concat([leb(2 * marker.length), marker])],
  ];
  const oracle = spawnSync("repo", ["tools", "exec", "--light", "python3", "--", "-I", "-c", `
import io, json, sys
def tail_offset(data):
    source = io.BytesIO(bytes.fromhex(data))
    extent = shift = 0
    while True:
        picked = source.read(1)[0]
        extent |= (picked & 127) << shift
        if picked < 128: break
        shift += 7
    if len(source.read(extent)) != extent: return None
    if source.read(8) != bytes.fromhex("895350520d0a1a0a"): return None
    return source.tell() - 8
print(json.dumps([[tail_offset(member) for member in archive] for archive in json.load(sys.stdin)]))
`], {input: JSON.stringify(documents.map(members => members.map(member => member.toString("hex")))), encoding: "utf8"});
  expect(oracle.status, oracle.stderr).toBe(0);
  expect(JSON.parse(oracle.stdout)).toEqual([[leb(marker.length).length + marker.length], [2], [2, 2], [null]]);
  const stamp = {artifact_id: "parent", artifact_kind: "s.energy", standard: "1", subset: "any"};
  for (const [index, {lane, refused}] of fixture.memberCases.entries()) {
    const members = documents[index]!.map((envelope_pack, ordinal) => {
      const artifact_id = `member-${ordinal + 1}`;
      return {ordinal: ordinal + 1, reference: {...stamp, artifact_id}, owner: {parent: stamp, slot: "fixture", child_id: artifact_id}, envelope_pack};
    });
    const archive = encodeDocumentArchiveBytes({parent_pack: Uint8Array.of(7), parent_spr: ordinaryHistory, members});
    expect(beyondStorageV1(archive), lane).toBe(refused);
  }
});

test("a native-shaped checkpoint state is outside the operation count limit", () => {
  const withHead = makeHistory(original, [], marker).history;
  const article = encodeDocumentArchiveBytes({parent_pack: Uint8Array.of(7), parent_spr: withHead, members: []});
  expect(beyondStorageV1(article)).toBe(false);
  const unknownVersion = Buffer.from(withHead);
  unknownVersion.writeUInt16LE(2, 8);
  const unidentified = encodeDocumentArchiveBytes({parent_pack: Uint8Array.of(7), parent_spr: unknownVersion, members: []});
  expect(beyondStorageV1(unidentified)).toBe(true);
  const headedOverLimit = makeHistory(overLimitEdit, [], marker).history;
  const refused = encodeDocumentArchiveBytes({parent_pack: Uint8Array.of(7), parent_spr: headedOverLimit, members: []});
  expect(beyondStorageV1(refused)).toBe(true);
});

test("an edit measurement works across arbitrary chunk boundaries", () => {
  const fixtures = [...editLaw.edits.map(law => Buffer.from(law.wireHex, "hex")), edit, overLimitEdit];
  for (const payload of fixtures) {
    const expected = measureHistoryEditOperationsV1(payload, 65536);
    expect(expected).toBeDefined();
    for (const width of [1, 3, 5, 64, 65536]) {
      const validator = createHistoryEditMeasurementV1(65536);
      for (let at = 0; at < payload.length; at += width) validator.write(payload.subarray(at, at + width));
      expect(validator.finish()).toEqual(expected);
    }
  }
  const incomplete = createHistoryEditMeasurementV1(65536);
  incomplete.write(edit.subarray(0, -1));
  expect(incomplete.finish()).toBeUndefined();
});

test("message content is not a storage count while the real message vector is bounded", async () => {
  const operation = Buffer.from(original);
  operation[1] = operation[1]! | 16;
  const message = (text: Uint8Array) => Buffer.concat([Buffer.of(0, 0, 1, 120), leb(text.length), text, Buffer.of(0, 0)]);
  const metadata = (count: number, rows: Uint8Array) => Buffer.concat([operation, Buffer.of(64, 0, 0, 0), leb(count), rows]);
  const ordinary = metadata(1, message(marker));
  const empty = message(Buffer.alloc(0));
  const oversized = metadata(65537, Buffer.alloc(empty.length * 65537, empty));
  for (const [payload, refused] of [[ordinary, false], [oversized, true]] as const) {
    const history = makeHistory(payload).history;
    const file = encodeDocumentArchiveBytes({parent_pack: Uint8Array.of(7), parent_spr: history, members: []});
    expect(beyondStorageV1(file)).toBe(refused);
    const compressed = frame(4, 7, Buffer.concat([leb(payload.length), deflateRawSync(payload)]));
    const compressedFile = encodeDocumentArchiveBytes({parent_pack: Uint8Array.of(7), parent_spr: makeHistory(original, [compressed]).history, members: []});
    expect(await beyondStorageForWriteV1(compressedFile)).toBe(refused);
  }
});

test("browser storage validates codec-one edits before publishing a revision", async () => {
  const compressedFrame = (payload: Uint8Array, extent = payload.length) => frame(4, 7, Buffer.concat([
    leb(extent), deflateRawSync(payload, {level: 0}),
  ]));
  const historyArchive = (frame: Uint8Array) => encodeDocumentArchiveBytes({
    parent_pack: Uint8Array.of(7), parent_spr: makeHistory(original, [frame]).history, members: [],
  });
  const memberHistory = makeHistory(original, [compressedFrame(overLimitEdit)]).history;
  const reference = {artifact_id: "member", artifact_kind: "s.energy", standard: "1", subset: "any"};
  const memberArchive = encodeDocumentArchiveBytes({
    parent_pack: Uint8Array.of(7), parent_spr: history, members: [{
      ordinal: 1,
      reference,
      owner: {parent: {...reference, artifact_id: "parent"}, slot: "fixture", child_id: reference.artifact_id},
      envelope_pack: Buffer.concat([Buffer.of(1, 7), memberHistory]),
    }],
  });
  const damagedFrame = compressedFrame(edit);
  damagedFrame[damagedFrame.length - 8] = damagedFrame[damagedFrame.length - 8]! ^ 1;
  const fixtures = [
    historyArchive(compressedFrame(edit)),
    historyArchive(compressedFrame(overLimitEdit)),
    historyArchive(compressedFrame(original, original.length + 1)),
    memberArchive,
    historyArchive(damagedFrame),
  ];
  expect(beyondStorageForWriteV1(archive)).toBe(false);
  expect(Buffer.from(fixtures[0]!).includes(marker)).toBe(true);
  expect(beyondStorageV1(fixtures[0]!)).toBe(false);
  const store = await createBrowserStoreV1(memoryRecordStoreV1());
  try {
    await withBrowserCustodyV1(locks, "compressed", async permit => {
      const custody = {generation: (await store.reserveCustody("compressed", permit)).generation, permit};
      const create = (bytes: Uint8Array) => store.openReserved("compressed", "Compressed", "s.energy", bytes, [], custody);
      for (const [index, {refused}] of fixture.compressedCases.entries()) {
        if (refused) await expect(create(fixtures[index]!)).rejects.toMatchObject({reason: "failed"});
      }
      expect(await store.committedRevision("compressed")).toBeNull();
      const callerBytes = fixtures[0]!.slice();
      const pending = create(callerBytes);
      callerBytes.fill(0);
      await pending;
      for (const [index, {refused}] of fixture.compressedCases.entries()) {
        if (refused) expect(await store.write("compressed", fixtures[index]!, 1, {custody})).toEqual({ok: false, reason: "failed"});
      }
      expect(await store.read("compressed")).toMatchObject({revision: 1, bytes: fixtures[0]});
    });
  } finally { store.close(); }
});

test("recognized string dictionary fields are content and cannot mask a real edit count", () => {
  const dictionary = (base: number, extent: number) => frame(3, 2, Buffer.concat([
    Buffer.of(1), leb(base), leb(1), leb(extent), marker,
  ]));
  const sources = [
    makeHistory(original, [dictionary(2, marker.length)]).history,
    makeHistory(original, [dictionary(2, marker.length + 1)]).history,
    makeHistory(original, [dictionary(0, marker.length)]).history,
    makeHistory(overLimitEdit, [dictionary(2, marker.length)]).history,
  ];
  for (const [index, {lane, refused}] of fixture.dictionaryCases.entries()) {
    const file = encodeDocumentArchiveBytes({parent_pack: Uint8Array.of(7), parent_spr: sources[index]!, members: []});
    expect(beyondStorageV1(file), lane).toBe(refused);
  }
});
