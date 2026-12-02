import { describe, expect, it } from "vitest";
import { Buffer } from "node:buffer";
import { strFromU8, strToU8, unzipSync, zipSync } from "fflate";
import fixture from "./🧫️xlsx-package.json";
import pins from "../🧫️fixtures/🚪️io-matrix.json";
import matrix from "../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧫️fixtures/🧮️program-matrix.json";
import { equivalentXlsxPackageV1 } from "./📦️xlsx-package.ts";

describe("XLSX package round trip", () => {
  it("compares all independently decoded ZIP parts against the neutral cases", () => {
    expect(fixture.schema).toBe("semio.hub.io-matrix-xlsx-package/v1");
    const zip = (parts: Record<string, string>, level: 0 | 6) => zipSync(Object.fromEntries(Object.entries(parts).map(([name, value]) => [name, strToU8(value)])), { level });
    for (const row of fixture.cases) {
      const left = zip(row.left, 0), right = zip(row.right, 6);
      const decoded = (bytes: Uint8Array) => Object.fromEntries(Object.entries(unzipSync(bytes)).sort(([a], [b]) => a.localeCompare(b)).map(([name, value]) => [name, Array.from(value)]));
      expect(JSON.stringify(decoded(left)) === JSON.stringify(decoded(right))).toBe(row.equivalent);
      expect(equivalentXlsxPackageV1(left, right)).toBe(row.equivalent);
    }
    expect(equivalentXlsxPackageV1(new Uint8Array([0]), new Uint8Array([0]))).toBe(false);
  });
  it("pins a distinct sentinel for the same rendered cell and picker", () => {
    const pin = pins.programs["stdio-office/xlsx"].imports[0]!;
    const edit = matrix.kindEdits["stdio-office/xlsx.set-cell"];
    expect(pin.via).toBe("picker");
    expect(pin.editedCell).toBe("A1");
    expect(edit.control).toContain('aria-label="A1"');
    expect(pin.reopenEdited.sentinel).not.toBe(edit.value);
  });
  it("rejects duplicate parts even when the remaining decoded bytes match", () => {
    const { name, alias, hidden, visible } = fixture.duplicateEntry;
    const original = Buffer.from(alias), duplicate = Buffer.from(name);
    expect(original.length).toBe(duplicate.length);
    const malformed = Buffer.from(zipSync({ [alias]: strToU8(hidden), [name]: strToU8(visible) }, { level: 0 }));
    let replaced = 0;
    for (let offset = malformed.indexOf(original); offset !== -1; offset = malformed.indexOf(original, offset + original.length)) {
      duplicate.copy(malformed, offset);
      replaced += 1;
    }
    expect(replaced).toBe(2);
    const normal = zipSync({ [name]: strToU8(visible) });
    const decoded = unzipSync(malformed);
    expect(Object.keys(decoded)).toEqual([name]);
    expect(strFromU8(decoded[name]!)).toBe(visible);
    expect(equivalentXlsxPackageV1(malformed, normal)).toBe(false);
    expect(equivalentXlsxPackageV1(normal, malformed)).toBe(false);
  });
});
