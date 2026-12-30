import { expect, test } from "bun:test";
import { encodeDocumentArchiveBytes, decodeDocumentArchiveBytes, DOCUMENT_ARCHIVE_MAXIMUM_BYTES, type DocumentArchivePack } from "@semio-tech/framework/wire-contracts";
import fixture from "./🔣️.json";
import { validateArchiveSizeV1 } from "../🟦️.ts";
import { documentArchivePairV1 } from "../../📦️archive-pair/🟦️.ts";

function sample(pack: number, spr: number, member: boolean): DocumentArchivePack {
  const reference = { artifact_id: "id🌿", artifact_kind: "kind", standard: "s", subset: "v" };
  return { parent_pack: new Uint8Array(pack), parent_spr: new Uint8Array(spr), members: member ? [{ ordinal: 129, reference, owner: { parent: reference, slot: "slot", child_id: "child" }, envelope_pack: new Uint8Array([5, 6, 7]) }] : [] };
}

test("measures the exact original encoder length for neutral archive fixtures", () => {
  for (const row of fixture.cases) {
    const value = sample(row.pack, row.spr, row.member);
    expect(validateArchiveSizeV1(value), row.id).toBe(row.expected);
    expect(encodeDocumentArchiveBytes(value).length, row.id).toBe(row.expected);
    const decoded = decodeDocumentArchiveBytes(encodeDocumentArchiveBytes(value));
    expect(validateArchiveSizeV1(decoded), row.id).toBe(encodeDocumentArchiveBytes(decoded).length);
  }
});

test("validates typed archive views without allocating an output byte array", () => {
  const archive = sample(512_000, 512_000, true);
  const original = globalThis.Uint8Array;
  let allocations = 0;
  const observed = new Proxy(original, { construct(target, args, newTarget) { allocations++; return Reflect.construct(target, args, newTarget); } });
  Object.defineProperty(globalThis, "Uint8Array", { configurable: true, writable: true, value: observed });
  try {
    expect(validateArchiveSizeV1(archive)).toBeGreaterThan(1_024_000);
    expect(allocations).toBe(0);
    encodeDocumentArchiveBytes(archive);
    expect(allocations).toBeGreaterThan(0);
  } finally { Object.defineProperty(globalThis, "Uint8Array", { configurable: true, writable: true, value: original }); }
});

test("preserves authored-array and detached-buffer refusals", () => {
  const invalid = { ...sample(0,0,false), parent_pack: [1n] } as unknown as DocumentArchivePack;
  expect(() => encodeDocumentArchiveBytes(invalid)).toThrow();
  expect(() => validateArchiveSizeV1(invalid)).toThrow();
  const buffer = new ArrayBuffer(8);
  const detached = { ...sample(0,0,false), parent_spr: new Uint8Array(buffer) };
  structuredClone(buffer, { transfer: [buffer] });
  expect(() => encodeDocumentArchiveBytes(detached)).toThrow();
  expect(() => validateArchiveSizeV1(detached)).toThrow();
  const tooMany = { ...sample(0,0,true), members: Array.from({ length: 1025 }, () => sample(0,0,true).members[0]!) };
  expect(() => encodeDocumentArchiveBytes(tooMany)).toThrow("document archive exceeds its fixed 1024-member authority");
  expect(() => validateArchiveSizeV1(tooMany)).toThrow("document archive exceeds its fixed 1024-member authority");
  const pretendOversize = new Uint8Array(0);
  Object.defineProperty(pretendOversize, "length", { value: DOCUMENT_ARCHIVE_MAXIMUM_BYTES });
  const oversized = { ...sample(0,0,false), parent_pack: pretendOversize };
  expect(() => encodeDocumentArchiveBytes(oversized)).toThrow("document archive exceeds its fixed byte authority");
  expect(() => validateArchiveSizeV1(oversized)).toThrow("document archive exceeds its fixed byte authority");
  const authored = { ...sample(0,0,false), parent_pack: [0, 2, 255] };
  expect(validateArchiveSizeV1(authored)).toBe(encodeDocumentArchiveBytes(authored).length);
});


test("nonempty pairs own byte-identical snapshots across mutation and detachment", async () => {
  for (const row of fixture.pairs) {
    const pack = Uint8Array.from(row.pack), spr = Uint8Array.from(row.spr);
    const expected = encodeDocumentArchiveBytes({ parent_pack: Array.from(pack), parent_spr: Array.from(spr), members: [] });
    const actual = documentArchivePairV1(pack, spr);
    expect(actual.parent_pack).toBeInstanceOf(Uint8Array);
    expect(actual.parent_spr).toBeInstanceOf(Uint8Array);
    expect(Buffer.from(actual.parent_pack).toString("hex")).toBe(row.packHex);
    expect(Buffer.from(actual.parent_spr).toString("hex")).toBe(row.sprHex);
    pack.fill(42); spr.fill(43);
    structuredClone(pack.buffer, { transfer: [pack.buffer] });
    structuredClone(spr.buffer, { transfer: [spr.buffer] });
    await Promise.resolve();
    expect(encodeDocumentArchiveBytes(actual), row.id).toEqual(expected);
  }
});

test("empty SPR keeps the existing full-archive decode and view semantics", () => {
  const encoded = encodeDocumentArchiveBytes(sample(2, 3, true));
  const expected = decodeDocumentArchiveBytes(encoded);
  const actual = documentArchivePairV1(encoded, new Uint8Array());
  expect(encodeDocumentArchiveBytes(actual)).toEqual(encodeDocumentArchiveBytes(expected));
  expect((actual.parent_pack as Uint8Array).buffer).toBe(encoded.buffer);
  (actual.parent_pack as Uint8Array)[0] = 77;
  expect((expected.parent_pack as Uint8Array)[0]).toBe(77);
  expect(() => documentArchivePairV1(Uint8Array.of(9), new Uint8Array())).toThrow();
});
