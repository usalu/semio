import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import rows from "./native-cargo-capture.json";
import { nativeCargoCaptureMatchesV1 } from "./native-cargo-capture.mjs";

test("native capture identifies the held source and successful child", () => {
  const db = new Database(":memory:");
  try {
    for (const row of rows) {
      const oracle = db.query("select coalesce(?1 = ?2 and ?3 = 0 and ?4 is null, 0) as accepted").get(row.sourceRoot, "/held", row.status, row.signal) as { accepted: number };
      expect(nativeCargoCaptureMatchesV1({ sourceRoot: row.sourceRoot, exit: { status: row.status, signal: row.signal } }, "/held")).toBe(row.accepted);
      expect(Boolean(oracle.accepted)).toBe(row.accepted);
    }
    expect(nativeCargoCaptureMatchesV1({}, "/held")).toBe(false);
  } finally { db.close(); }
});
