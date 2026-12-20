import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./xlsx-scope.json" with { type: "json" };
import { preparedActivationCompleteV1, preparedBootCompleteV1 } from "../📋️held-policy.ts";

test("held XLSX boot requires every selected current component", () => {
  using db = new Database(":memory:");
  const complete = db.query(`
    SELECT (SELECT count(*) FROM json_each(?1)) = (SELECT count(*) FROM json_each(?2))
       AND (SELECT count(*) FROM json_each(?1)) = (SELECT count(*) FROM json_each(?3))
       AND (SELECT count(*) FROM json_each(?2)) = (SELECT count(*) FROM json_each(?4))
       AND NOT EXISTS (SELECT value FROM json_each(?1) EXCEPT SELECT value FROM json_each(?2))
       AND NOT EXISTS (SELECT value FROM json_each(?1) EXCEPT SELECT value FROM json_each(?3))
       AND NOT EXISTS (SELECT value FROM json_each(?4) WHERE value != 'current') AS ok
  `);
  for (const context of fixture.contexts) {
    const scope = "scope" in context ? context.scope : undefined;
    expect(preparedBootCompleteV1(context.variant, 0, scope)).toBe(true);
    expect(preparedBootCompleteV1(context.variant, 1, scope)).toBe(!context.strict);
    for (const row of fixture.cases) {
      const expected = complete.get(
        JSON.stringify(fixture.selected), JSON.stringify(row.session),
        JSON.stringify(row.prepared), JSON.stringify(row.sources),
      ) as { ok: number };
      expect(Boolean(expected.ok)).toBe(row.accepted);
      expect(preparedActivationCompleteV1(context.variant, fixture.selected, row.session, row.prepared, row.sources, scope))
        .toBe(!context.strict || Boolean(expected.ok));
    }
  }
});
