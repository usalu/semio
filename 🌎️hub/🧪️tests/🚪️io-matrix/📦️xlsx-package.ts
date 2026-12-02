import { unzipSync } from "fflate";

function uniqueParts(bytes: Uint8Array) {
  const seen = new Set<string>();
  const parts = unzipSync(bytes, { filter: ({ name }) => {
    if (seen.has(name)) throw new Error(`Duplicate package part: ${name}`);
    seen.add(name);
    return true;
  } });
  if (Object.keys(parts).length !== seen.size) throw new Error("Package part inventory changed during decoding");
  return parts;
}

/** 📦️ Compares every uncompressed package part while ignoring ZIP container metadata. */
export function equivalentXlsxPackageV1(first: Uint8Array, second: Uint8Array): boolean {
  try {
    const left = uniqueParts(first), right = uniqueParts(second);
    const names = Object.keys(left).sort(), other = Object.keys(right).sort();
    return names.length > 0 && names.length === other.length && names.every((name, index) => {
      const a = left[name]!, b = right[name];
      return name === other[index] && b !== undefined && a.length === b.length && a.every((byte, offset) => byte === b[offset]);
    });
  } catch { return false; }
}
