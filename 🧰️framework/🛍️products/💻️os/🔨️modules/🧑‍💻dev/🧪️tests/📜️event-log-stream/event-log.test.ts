import { expect, spyOn, test } from "bun:test";
import { appendFileSync, mkdtempSync, readFileSync, rmSync, statSync, truncateSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import frame from "./🧫️archive-frame.json";
import appends from "../../../🏪️store/🔄️sync/🖥️native/🧪️tests/💾️durability/appends.json";
import largeLaw from "../../../📡️spr/🧵️channel/🧪️tests/🧫️fixtures/📦️large-archive/🔣️.json";
import { appendArchive, eventLogChecksum, eventLogPath, readLatestArchive } from "../../🔌️vite-plugins/🗄️backbone-storage/📜️event-log/🟦️.ts";
import { decodeDocumentArchiveBytes, encodeDocumentArchiveBytes } from "../../../../../../🔨️modules/🪢️wire-contracts/🟦️.ts";

const MASK = (1n << 64n) - 1n;
const splitmix = (seed: string, length: number) => {
  const out = new Uint8Array(Math.ceil(length / 8) * 8), view = new DataView(out.buffer);
  let state = BigInt(seed);
  for (let at = 0; at < out.length; at += 8) {
    state = (state + 0x9E3779B97F4A7C15n) & MASK;
    let z = ((state ^ (state >> 30n)) * 0xBF58476D1CE4E5B9n) & MASK;
    z = ((z ^ (z >> 27n)) * 0x94D049BB133111EBn) & MASK;
    view.setBigUint64(at, (z ^ (z >> 31n)) & MASK, true);
  }
  return out.subarray(0, length);
};

test("the streamed folder event log hashes, appends and reads a large archive exactly as the neutral law frames it", () => {
  const row = largeLaw.cases[0]!;
  const archive = encodeDocumentArchiveBytes({ parent_pack: splitmix(row.packSeed, row.packBytes), parent_spr: splitmix(row.sprSeed, row.sprBytes), members: [] });
  expect(eventLogChecksum(archive).toString(16).padStart(16, "0")).toBe(row.fnv1a64);
  const folder = mkdtempSync(join(tmpdir(), "semio-event-log-"));
  try {
    const path = eventLogPath(folder);
    appendArchive(path, "doc-1", "s.test", archive);
    expect(readLatestArchive(path, "doc-1")).toEqual(archive);
    const small = encodeDocumentArchiveBytes({ parent_pack: [1, 2, 3], parent_spr: [4], members: [] });
    appendArchive(path, "doc-2", "s.test", small);
    expect(readLatestArchive(path, "doc-2")).toEqual(small);
    expect(readLatestArchive(path, "doc-1")).toEqual(archive);
    expect(readLatestArchive(path, "absent")).toBeNull();
    const intact = statSync(path).size;
    appendFileSync(path, Buffer.from("SEMIOEL1-interrupted"));
    appendArchive(path, "doc-2", "s.test", small);
    expect(readLatestArchive(path, "doc-1")).toEqual(archive);
    expect(statSync(path).size).toBeGreaterThan(intact);
    truncateSync(path, intact - 5);
    expect(readLatestArchive(path, "doc-1")).toEqual(archive);
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});

test("the folder event log index follows appends, in-place rewrites and replacement without rescanning unchanged records", () => {
  const folder = mkdtempSync(join(tmpdir(), "semio-event-log-index-"));
  try {
    const path = eventLogPath(folder);
    const pack = (value: number) => encodeDocumentArchiveBytes({ parent_pack: [value], parent_spr: [], members: [] });
    appendArchive(path, "a", "s.test", pack(1));
    expect(readLatestArchive(path, "a")).toEqual(pack(1));
    appendArchive(path, "a", "s.test", pack(2));
    appendArchive(path, "b", "s.test", pack(3));
    expect(readLatestArchive(path, "a")).toEqual(pack(2));
    const grown = statSync(path).size;
    truncateSync(path, 0);
    appendArchive(path, "c", "s.test", pack(4));
    expect(statSync(path).size).toBeLessThan(grown);
    expect(readLatestArchive(path, "a")).toBeNull();
    expect(readLatestArchive(path, "c")).toEqual(pack(4));
    rmSync(path);
    expect(readLatestArchive(path, "c")).toBeNull();
    appendArchive(path, "d", "s.test", pack(5));
    expect(readLatestArchive(path, "c")).toBeNull();
    expect(readLatestArchive(path, "d")).toEqual(pack(5));
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});


test("browser and native archive frames have the same two-length grammar", () => {
  expect(readFileSync(new URL("./🧫️archive-frame.bin", import.meta.url)).toString("hex")).toBe(frame.frameHex + frame.pairFrameHex);
  const folder = mkdtempSync(join(tmpdir(), "semio-event-native-frame-"));
  const clock = spyOn(Date, "now").mockReturnValue(frame.timestamp);
  try {
    const path = eventLogPath(folder);
    const archive = Uint8Array.from(Buffer.from(frame.archiveHex, "hex"));
    appendArchive(path, frame.documentId, frame.schema, archive);
    expect(readFileSync(path).toString("hex")).toBe(frame.frameHex);
    const nativePath = join(folder, "native.semio");
    writeFileSync(nativePath, Buffer.from(frame.frameHex, "hex"));
    expect(readLatestArchive(nativePath, frame.documentId)).toEqual(archive);
    appendFileSync(nativePath, Buffer.from(frame.pairFrameHex, "hex"));
    expect(readLatestArchive(nativePath, frame.documentId)).toBeNull();
  } finally { clock.mockRestore(); rmSync(folder, { recursive: true, force: true }); }
});

test("native archive lengths reject malformed suffix and ignore a torn final record", () => {
  const folder = mkdtempSync(join(tmpdir(), "semio-event-native-tail-"));
  try {
    const path = eventLogPath(folder);
    const archive = Uint8Array.from(Buffer.from(frame.archiveHex, "hex"));
    appendArchive(path, frame.documentId, frame.schema, archive);
    const valid = readFileSync(path);
    appendFileSync(path, Buffer.from(frame.frameHex, "hex").subarray(0, 30));
    expect(readLatestArchive(path, frame.documentId)).toEqual(archive);
    const malformed = Buffer.from(frame.frameHex, "hex");
    malformed.writeBigUInt64LE(1n, malformed.length - 8);
    const checksum = eventLogChecksum(malformed.subarray(24));
    malformed.writeBigUInt64LE(checksum, 16);
    writeFileSync(path, Buffer.concat([valid, malformed]));
    expect(() => readLatestArchive(path, frame.documentId)).toThrow();
    const withSecondary = Buffer.concat([Buffer.from(frame.frameHex, "hex"), Buffer.from([9])]);
    withSecondary.writeBigUInt64LE(1n, withSecondary.length - 9);
    withSecondary.writeBigUInt64LE(BigInt(withSecondary.length - 24), 8);
    withSecondary.writeBigUInt64LE(eventLogChecksum(withSecondary.subarray(24)), 16);
    const secondaryPath = join(folder, "secondary.semio");
    writeFileSync(secondaryPath, withSecondary);
    expect(readLatestArchive(secondaryPath, frame.documentId)).toEqual(archive);
    const invalidMetadata = Buffer.from(frame.frameHex, "hex");
    invalidMetadata[24 + 13 + frame.documentId.length + 4] = 255;
    invalidMetadata.writeBigUInt64LE(eventLogChecksum(invalidMetadata.subarray(24)), 16);
    const metadataPath = join(folder, "metadata.semio");
    writeFileSync(metadataPath, invalidMetadata);
    expect(() => readLatestArchive(metadataPath, frame.documentId)).toThrow();
  } finally { rmSync(folder, { recursive: true, force: true }); }
});

/** ➕️ One append record framed by hand, as the native log writes it. */
const appendRecord = (key: string, metadata: string, tail: Uint8Array): Uint8Array => {
  const texts = [key, metadata].map((text) => Buffer.from(text));
  const sized = (bytes: Uint8Array, width: 4 | 8) => { const head = Buffer.alloc(width); width === 4 ? head.writeUInt32LE(bytes.length) : head.writeBigUInt64LE(BigInt(bytes.length)); return Buffer.concat([head, bytes]); };
  const payload = Buffer.concat([Buffer.from([5]), Buffer.alloc(8), sized(texts[0]!, 4), sized(texts[1]!, 4), sized(tail, 8), sized(new Uint8Array(0), 8)]);
  const header = Buffer.alloc(24);
  header.write("SEMIOEL1");
  header.writeBigUInt64LE(BigInt(payload.length), 8);
  header.writeBigUInt64LE(eventLogChecksum(payload), 16);
  return Buffer.concat([header, payload]);
};

test("appended history reads joined, and an append torn at any byte reads as the last acknowledged state", () => {
  const folder = mkdtempSync(join(tmpdir(), "semio-event-log-append-"));
  try {
    const path = eventLogPath(folder);
    let spr = Buffer.from(appends.spr);
    const carrier = () => ({ parent_pack: Buffer.from(appends.pack), parent_spr: spr, members: [] });
    appendArchive(path, appends.document, appends.schema, encodeDocumentArchiveBytes(carrier()));
    for (const tail of appends.tails) {
      const acknowledged = readFileSync(path);
      const complete = Buffer.concat([acknowledged, appendRecord(appends.document, appends.schema, Buffer.from(tail))]);
      for (let cut = acknowledged.length; cut < complete.length; cut += 1) {
        writeFileSync(path, complete.subarray(0, cut));
        expect(Buffer.from(decodeDocumentArchiveBytes(readLatestArchive(path, appends.document)!).parent_spr as Uint8Array)).toEqual(spr);
      }
      writeFileSync(path, complete);
      spr = Buffer.concat([spr, Buffer.from(tail)]);
      expect(Buffer.from(decodeDocumentArchiveBytes(readLatestArchive(path, appends.document)!).parent_spr as Uint8Array)).toEqual(spr);
    }
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});
