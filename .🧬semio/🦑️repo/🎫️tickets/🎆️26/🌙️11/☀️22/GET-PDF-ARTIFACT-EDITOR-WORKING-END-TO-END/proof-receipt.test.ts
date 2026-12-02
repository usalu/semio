import { expect, test } from "bun:test";
import fixture from "./proof-cases.json";
import { verifiedCoreReceipts, type CoreReceipt } from "./browser-fingerprint.ts";

test("verified core receipts require every successfully delivered expected digest", () => {
  for (const row of fixture.cases) expect(verifiedCoreReceipts(fixture.expected, Object.keys(fixture.expected), row.served as Record<string, CoreReceipt[]>), row.name).toBe(row.accepted);
});
