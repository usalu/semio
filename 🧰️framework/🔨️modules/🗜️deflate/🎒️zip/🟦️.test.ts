import { expect, test } from "bun:test";
import { strToU8, unzipSync, zipSync } from "three/addons/libs/fflate.module.js";
import cooperative from "./🔣️cooperative.json";
import descriptor from "./🔣️stored.json";
import { readStoredZip, readStoredZipRanges, writeZip, writeZipCooperatively } from "./🟦️.ts";

test("reads exact portable members written by an independent ZIP implementation", () => {
  const members = { "catalog.json": strToU8('{"x":-0.0}'), "meshes/0.glb": Uint8Array.of(0, 3, 5, 255) };
  const zip = zipSync(members, { level: 0 });
  const result = readStoredZip(zip, 2);
  expect(result).toEqual(Object.entries(members).map(([name, bytes]) => ({ name, bytes })));
  expect(result[0]!.bytes.buffer).toBe(zip.buffer);
  expect(() => readStoredZip(zip, 1)).toThrow();
  expect(() => readStoredZip(zipSync(members), 2)).toThrow();
});

test("rejects a corrupt extent, header or checksum", () => {
  const zip = writeZip([{ name: "catalog.json", bytes: Uint8Array.of(1, 2, 3) }]);
  for (const index of [6, 8, 14, 18, 30, 42, zip.length - 6]) {
    const changed = zip.slice();
    changed[index] = changed[index]! ^ 1;
    expect(() => readStoredZip(changed, 1), String(index)).toThrow();
  }
  expect(() => readStoredZip(zip.subarray(0, zip.length - 1), 1)).toThrow();
});

test("reads and validates the data descriptor used by native catalog downloads", () => {
  const zip = Uint8Array.from(Buffer.from(descriptor.archive, "hex"));
  const [entry] = readStoredZip(zip, 1);
  expect(entry?.name).toBe(descriptor.member);
  expect(new TextDecoder().decode(entry?.bytes)).toBe(descriptor.text);
  const position = entry!.bytes.byteOffset - zip.byteOffset + entry!.bytes.length;
  zip[position + 4] = zip[position + 4]! ^ 1;
  expect(() => readStoredZip(zip, 1)).toThrow();
});

test("ranged and contiguous ZIP readers agree on descriptors and commented directory endings", async () => {
  const members = { "catalog.json": strToU8("A"), "meshes/0.glb": Uint8Array.of(3, 5, 255) };
  const commented = Uint8Array.from(zipSync(members, { level: 0, comment: "stored suite comment" }));
  const withDescriptor = Uint8Array.from(Buffer.from(descriptor.archive, "hex"));
  for (const archive of [commented, withDescriptor]) {
    const found = await readStoredZipRanges(archive.length, 2, async (from, to) => archive.slice(from, to), { signal: new AbortController().signal });
    const direct = readStoredZip(archive, 2);
    expect(found.map(({ name, start, length }) => ({ name, bytes: [...archive.subarray(start, start + length)] })))
      .toEqual(direct.map(({ name, bytes }) => ({ name, bytes: [...bytes] })));
  }
  withDescriptor[withDescriptor.length - 22 - 46 - descriptor.member.length - 12] ^= 1;
  await expect(readStoredZipRanges(withDescriptor.length, 1, async (from, to) => withDescriptor.slice(from, to),
    { signal: new AbortController().signal })).rejects.toThrow("stored-zip.invalid");
});

test("a ZIP comment that looks like an end record keeps the actual directory", async () => {
  const clean = Buffer.from(descriptor.archive, "hex");
  const comment = Buffer.from(descriptor.commentWithFalseEndRecord, "hex");
  const archive = Buffer.concat([clean, comment]);
  archive.writeUInt16LE(comment.length, clean.length - 2);
  const expected = [{ name: descriptor.member, bytes: strToU8(descriptor.text) }];
  expect(readStoredZip(archive, 1).map(({ name, bytes }) => ({ name, bytes: Uint8Array.from(bytes) }))).toEqual(expected);
  const ranged = await readStoredZipRanges(archive.length, 1, async (from, to) => archive.subarray(from, to), { signal: new AbortController().signal });
  expect(ranged.map(({ name, start, length }) => ({ name, bytes: Uint8Array.from(archive.subarray(start, start + length)) }))).toEqual(expected);
});

test("ranged ZIP verification stops before another payload window after cancellation", async () => {
  const archive = writeZip([{ name: "big", bytes: new Uint8Array(2 * 65536 + 1) }]);
  const cancel = new AbortController();
  const updates: number[] = [];
  let afterCancel = 0;
  const cancelled = readStoredZipRanges(archive.length, 1, async (from, to) => {
    if (cancel.signal.aborted) afterCancel++;
    return archive.slice(from, to);
  }, { signal: cancel.signal, progress: done => { updates.push(done); cancel.abort(); } });
  await expect(cancelled).rejects.toHaveProperty("name", "AbortError");
  expect(updates).toEqual([65536]);
  expect(afterCancel).toBe(0);
});

test("cooperative ZIP matches the portable writer and can cancel between chunks", async () => {
  const entries = [{ name: cooperative.member, bytes: new Uint8Array(cooperative.memberBytes).fill(cooperative.fillByte) }];
  let yields = 0;
  const signal = new AbortController().signal;
  const result = await writeZipCooperatively(entries, { signal, yieldToHost: async () => { yields++; } }, cooperative.comment);
  expect(result).toEqual(writeZip(entries, cooperative.comment));
  expect(readStoredZip(result, 1)[0]!.bytes).toEqual(entries[0]!.bytes);
  expect(unzipSync(result)[cooperative.member]).toEqual(entries[0]!.bytes);
  expect(yields).toBeGreaterThanOrEqual(cooperative.cancelAfterHostYield);
  const cancel = new AbortController();
  let cancelYields = 0;
  await expect(writeZipCooperatively(entries, {
    signal: cancel.signal,
    yieldToHost: async () => { if (++cancelYields === cooperative.cancelAfterHostYield) cancel.abort(); },
  })).rejects.toHaveProperty("name", "AbortError");
  expect(cancelYields).toBe(cooperative.cancelAfterHostYield);
});
