import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import fixture from "./raster-license-source.json" with { type: "json" };
import { assertRasterLicenseSourceV1 } from "./release/license-source.ts";

for (const row of fixture.cases) test(row.name, () => {
  const lock = row.lock === null ? undefined : createHash("sha256").update(fixture.locks[row.lock as keyof typeof fixture.locks]).digest("hex");
  const check = () => assertRasterLicenseSourceV1(row.inventoryComponentSha256, lock, row.receipt, JSON.stringify(row.sources) + "\n");
  if (row.success) expect(check).not.toThrow();
  else expect(check).toThrow();
});
