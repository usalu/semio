import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { matchesSnapshotExecutable } from "./connected-pdf-source.ts";
import cases from "./connected-pdf-source-vectors.json";

test("the published MCP executable matches the captured compiler output", () => {
  const db = new Database(":memory:");
  try {
    const same = db.query("SELECT ? = ? AND ? = ? AND ? = ? AS match");
    for (const row of cases) {
      const { observed, published, match } = row;
      expect(matchesSnapshotExecutable(observed, published)).toBe(match);
      expect(same.get(observed.digest, published.digest, observed.bytes, published.bytes, observed.permissions, published.permissions)).toEqual({ match: Number(match) });
    }
  } finally {
    db.close();
  }
});
