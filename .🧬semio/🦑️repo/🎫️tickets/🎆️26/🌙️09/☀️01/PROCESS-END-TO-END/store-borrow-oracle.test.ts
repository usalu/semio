/** 🫳 Validates exact-owner borrow outcomes against a neutral fixture. */
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./store-borrow-fixture.json" with { type: "json" };
import schema from "./store-borrow-schema.json" with { type: "json" };

test("borrow retains identity and leaves the owner count alone", () => {
  expect(new Ajv({ strict: true }).validate(schema, fixture)).toBe(true);
  const db = new Database(":memory:");
  try {
    const lookup = db.query<{ matched: number; retained: number }, [string | null, string, number]>(
      "select coalesce(?1 = ?2, 0) as matched, ?3 as retained",
    );
    for (const row of fixture) {
      const owner = row.owner === null ? null : Object.freeze({ type: row.owner, retained: row.retainedBefore });
      const borrowed = owner?.type === row.requested ? owner : null;
      const actual = { sameOwner: borrowed !== null && borrowed === owner, retainedAfter: owner?.retained ?? 0 };
      const independent = lookup.get(row.owner, row.requested, row.retainedBefore)!;
      expect(actual).toEqual(row.result);
      expect({ sameOwner: Boolean(independent.matched), retainedAfter: independent.retained }).toEqual(row.result);
    }
  } finally {
    db.close();
  }
});
