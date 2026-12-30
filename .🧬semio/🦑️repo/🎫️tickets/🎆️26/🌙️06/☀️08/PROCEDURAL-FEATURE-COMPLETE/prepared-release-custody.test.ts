import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import schema from "./prepared-release-custody.schema.json";
import fixture from "./prepared-release-custody.json";

test("the neutral prepared-release custody premises agree with SQLite", () => {
  const ajv = new Ajv({ allErrors: true });
  const validate = ajv.compile(schema);
  expect(validate(fixture), JSON.stringify(validate.errors)).toBe(true);
  const fields = Object.keys(schema.properties.cases.items.properties.facts.properties);
  const sql = new Database(":memory:");
  try {
    const statement = sql.query("SELECT " + fields.map(() => "?").join(" AND ") + " AS accepted");
    for (const row of fixture.cases) {
      const actual = fields.every((field) => row.facts[field as keyof typeof row.facts]);
      const oracle = statement.get(...fields.map((field) => Number(row.facts[field as keyof typeof row.facts]))) as { accepted: number };
      expect(actual).toBe(row.accept);
      expect(Boolean(oracle.accepted)).toBe(row.accept);
    }
    expect(validate({ cases: [{name:"forged", facts:{}, accept:true}] })).toBe(false);
  } finally { sql.close(); }
});
