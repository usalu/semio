import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import law from "./🔣️treasury.json";

test("tenure treasury remainders match an independent 64-bit subtraction", () => {
  const db = new Database(":memory:");
  try {
    for (const { epochs, perEpoch, left } of law.cases) {
      const { rest } = db.query("select ? - ? * ? as rest").get(law.treasury, epochs, perEpoch) as { rest: number };
      expect(rest < 0 ? null : rest).toBe(left);
    }
  } finally {
    db.close();
  }
});
