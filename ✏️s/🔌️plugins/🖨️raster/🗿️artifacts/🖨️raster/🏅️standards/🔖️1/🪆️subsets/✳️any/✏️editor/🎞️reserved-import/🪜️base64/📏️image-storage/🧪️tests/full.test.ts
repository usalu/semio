/** 🧪️ Checks the shared full-document vectors with exact integer arithmetic. */
import { expect, test } from "bun:test";
import fixture from "./full.json";

test("🈵️ a new image is admitted only while the archive stays loadable with it", () => {
  for (const row of fixture.cases) {
    const growth = Number((BigInt(row.raw) * BigInt(fixture.tenthsPerRawByte)) / 10n);
    expect([row.extent, row.raw, row.raw === 0 || row.extent + growth < fixture.maximumBytes]).toEqual([row.extent, row.raw, row.admitted]);
  }
});
