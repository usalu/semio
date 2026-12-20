import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import schema from "../🧫️fixtures/📊️counter-display.schema.json";
import fixture from "../🧫️fixtures/📊️counter-display.json";

test("counter presentation agrees with an independent SQL join", () => {
  expect(new Ajv({strict:true}).validate(schema, fixture)).toBe(true);
  for (const row of fixture.rows) {
    const db = new Database(":memory:");
    try {
      db.exec("CREATE TABLE definitions (ordinal INTEGER PRIMARY KEY, id TEXT, en TEXT, de TEXT); CREATE TABLE counters (ordinal INTEGER PRIMARY KEY, value INTEGER)");
      row.definitions.forEach((value, index) => db.query("INSERT INTO definitions VALUES (?, ?, ?, ?)").run(index, value.id, value.en, value.de));
      row.values.forEach(value => db.query("INSERT INTO counters VALUES (?, ?)").run(value.counter, value.value));
      const joined = db.query("SELECT definitions.id, definitions.en, definitions.de, counters.value FROM definitions JOIN counters USING (ordinal) ORDER BY ordinal").all() as {id:string; en:string; de:string; value:number}[];
      expect(joined.map(value => value.en + ": " + value.value)).toEqual(row.expectedEn);
      expect(joined.map(value => value.de + ": " + value.value)).toEqual(row.expectedDe);
      for (const [locale, expected] of [["en", row.resolvedEn], ["de", row.resolvedDe]] as const) {
        const decided = joined.find(value => value.id === "decided"), total = joined.find(value => value.id === "total");
        expect(decided && total ? decided[locale] + ": " + decided.value + "/" + total.value : null).toBe(expected);
      }
    } finally { db.close(); }
  }
});
