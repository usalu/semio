import { expect, test } from "bun:test";
import Ajv from "ajv";
import { Database } from "bun:sqlite";
import fixture from "./🔣️.json";
import schema from "./🧬️schema/🔣️.json";

test("default frame claims saturate the shared process page budget", () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const db = new Database(":memory:");
  const row = db.query("select ((? + ? - 1) / ? + ?) as pages").get(fixture.uploadBytes, fixture.pageBytes, fixture.pageBytes, fixture.commandPages) as { pages: number };
  expect(row.pages).toBe(6144);
  expect(row.pages * fixture.concurrentInputs).toBeLessThanOrEqual(fixture.processPages);
  expect(row.pages * (fixture.concurrentInputs + 1) <= fixture.processPages).toBe(fixture.thirdAdmitted);
  db.close();
});
