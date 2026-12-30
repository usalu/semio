import { test, expect } from "bun:test";
import { encodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import fixture from "./🧫️copy-native-roots.json" with { type: "json" };

import { largePortableExtentV1, copiedDocumentIdsV1, nativeArchiveIdentityV1, completeNativeCopyRootsV1 } from "./📜️copy-witness.mjs";

test("large copy requires a complete over-8-MiB canonical archive and two retained identities", () => {
  const bytes = new Uint8Array(16 + 8388609);
  bytes.set(new TextEncoder().encode("SEMIOAP1"));
  new DataView(bytes.buffer).setBigUint64(8, 8388609n);
  expect(largePortableExtentV1(bytes)).toBe(8388609);
  new DataView(bytes.buffer).setBigUint64(8, 8388608n);
  expect(() => largePortableExtentV1(bytes)).toThrow();
  new DataView(bytes.buffer).setBigUint64(8, 8388610n);
  expect(() => largePortableExtentV1(bytes)).toThrow();
  expect(copiedDocumentIdsV1(["original"], ["original", "copy"])).toEqual({ original: "original", copy: "copy" });
  expect(() => copiedDocumentIdsV1(["original"], ["original"])).toThrow();
  expect(() => copiedDocumentIdsV1(["original"], ["copy", "other"])).toThrow();
  expect(copiedDocumentIdsV1(["original", "blank"], ["blank", "copy", "original"], "original")).toEqual({ original: "original", copy: "copy" });
  expect(() => copiedDocumentIdsV1(["original", "blank"], ["blank", "copy", "other"], "original")).toThrow();
});

function wrapped(canonical, wrapper) {
  if (wrapper === "canonical") return canonical;
  if (wrapper === "portable") {
    const prefix = Buffer.alloc(16);
    prefix.write("SEMIOAP1");
    prefix.writeBigUInt64BE(BigInt(canonical.length), 8);
    return Buffer.concat([prefix, canonical]);
  }
  const header = Buffer.from(JSON.stringify({ format: 1, schema: "remodeling.scene", name: "Fixture", archive: canonical.length, blobs: [] }));
  return Buffer.concat([Buffer.from(`semio-document\n${header.length}\n`), header, canonical]);
}

for (const row of fixture.archives) test(row.name, () => {
  const canonical = encodeDocumentArchiveBytes({ parent_pack: new Uint8Array(), parent_spr: Buffer.from(row.spr, "hex"), members: [] });
  const archived = wrapped(canonical, row.wrapper);
  if (row.expected === null) expect(() => nativeArchiveIdentityV1(archived)).toThrow();
  else expect(nativeArchiveIdentityV1(archived)).toEqual({ id: row.expected, schema: "remodeling.scene" });
});

test("copies require a different native root and the unchanged original root", () => {
  for (const { accepted, ...roots } of fixture.copyRoots) expect(completeNativeCopyRootsV1(roots)).toBe(accepted);
});
