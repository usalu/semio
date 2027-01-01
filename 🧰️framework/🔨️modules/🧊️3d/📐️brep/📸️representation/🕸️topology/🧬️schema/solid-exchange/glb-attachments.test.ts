import { expect, test } from "bun:test";
import { isBrepSourceCarrier, MAX_BREP_SOURCE_PREFIX_BYTES, MAX_BREP_SOURCE_BYTES, MAX_BREP_TOPOLOGY_BYTES, brepRawBufferView } from "./glb-attachments.ts";

test("bounded carrier prefixes validate the claim and exact declared extent", () => {
  const bytes = new Uint8Array([83, 66, 82, 80, 1, 1, 1, 1, 0, 3, 0, 0, 0, 65, 1, 2, 3]);
  expect(MAX_BREP_SOURCE_PREFIX_BYTES).toBe(13 + 1024);
  expect(MAX_BREP_SOURCE_BYTES).toBe(MAX_BREP_SOURCE_PREFIX_BYTES + 4 * 1024 * 1024);
  expect(isBrepSourceCarrier(bytes)).toBe(true);
  expect(isBrepSourceCarrier(bytes.subarray(0, 14), bytes.length)).toBe(true);
  expect(() => isBrepSourceCarrier(bytes.subarray(0, 13), bytes.length)).toThrow();
  expect(() => isBrepSourceCarrier(bytes.subarray(0, 14), bytes.length + 1)).toThrow();
  const invalid = bytes.slice(); invalid[13] = 255;
  expect(() => isBrepSourceCarrier(invalid.subarray(0, 14), invalid.length)).toThrow();
});

import carrierCases from "./brep-carrier-limits.json";

test("large attachments require a bounded source carrier", () => {
  for (const row of carrierCases) {
    let bytes: Uint8Array;
    if (row.kind === "plain") bytes = new Uint8Array(row.length!);
    else {
      const id = new TextEncoder().encode(row.id!.repeat(row.repeat ?? 1));
      bytes = new Uint8Array(13 + id.length + row.pack!);
      bytes.set([83, 66, 82, 80, 1, 1, 1]);
      const header = new DataView(bytes.buffer);
      header.setUint16(7, id.length, true);
      header.setUint32(9, row.pack!, true);
      bytes.set(id, 13);
      if (row.bad === "magic") bytes[0] = 0;
      if (row.bad === "version") bytes[4] = 0;
      if (row.bad === "unit") bytes[5] = 0;
      if (row.bad === "frame") bytes[6] = 0;
      if (row.bad === "extent") header.setUint32(9, row.pack! - 1, true);
      if (row.bad === "utf8") bytes[13] = 255;
    }
    let carrier = false;
    try { carrier = isBrepSourceCarrier(bytes); } catch {}
    const view = { buffer: 0, byteLength: bytes.length, ...(row.view === "zeroStride" ? { byteStride: 0 } : {}),
      ...(row.view === "compressed" ? { extensions: { EXT_meshopt_compression: {} } } : {}),
      ...(row.view === "invalidExtensions" ? { extensions: "invalid" } : {}) };
    expect(bytes.length <= MAX_BREP_TOPOLOGY_BYTES || (!!brepRawBufferView(view, MAX_BREP_SOURCE_BYTES) && carrier)).toBe(row.ok);
  }
});
