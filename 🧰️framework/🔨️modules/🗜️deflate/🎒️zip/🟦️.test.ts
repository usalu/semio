import { expect, test } from "bun:test";
import { strToU8, zipSync } from "three/addons/libs/fflate.module.js";
import descriptor from "./🔣️stored.json";
import { readStoredZip, writeZip } from "./🟦️.ts";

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
