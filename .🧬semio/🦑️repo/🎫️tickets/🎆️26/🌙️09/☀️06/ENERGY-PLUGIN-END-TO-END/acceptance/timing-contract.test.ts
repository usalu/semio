import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import contract from "./timing-contract.json";
import {validCoreTimings} from "./timing-contract.ts";

test("core measurements follow the neutral contract and independent Ajv and SQLite checks", () => {
  const rowValid = new Ajv({strictNumbers: true}).compile({type: "object", required: ["name", "unit", "value"], properties: {name: {type: "string"}, unit: {type: "string"}, value: {type: "number", minimum: 0}}});
  const db = new Database(":memory:");
  db.run("create table observed (name text, unit text, valid integer)");
  const insert = db.query("insert into observed values (?, ?, ?)");
  const count = db.query("select count(*) as n, sum(valid) as valid from observed where name = ? and unit = ?");
  for (const sample of contract.cases) {
    const rows: {name: string; unit: string; value: unknown}[] = contract.required.map(row => ({...row, value: 42}));
    switch (sample.change) {
      case "extra": rows.push({name: "other", unit: "KiB", value: 12}); break;
      case "missing": rows.pop(); break;
      case "duplicate": rows.push({...rows[0]!}); break;
      case "negative": rows[0]!.value = -1; break;
      case "nan": rows[0]!.value = NaN; break;
      case "infinity": rows[0]!.value = Infinity; break;
      case "null": rows[0]!.value = null; break;
      case "unit": rows[0]!.unit = "s"; break;
    }
    db.run("delete from observed");
    for (const row of rows) insert.run(row.name, row.unit, Number(rowValid(row)));
    const oracle = contract.required.every(row => {
      const result = count.get(row.name, row.unit) as {n: number; valid: number | null};
      return result.n === 1 && result.valid === 1 && rows.filter(candidate => candidate.name === row.name).length === 1;
    });
    expect(oracle).toBe(sample.valid);
    expect(validCoreTimings({measures: rows})).toBe(oracle);
  }
  expect(validCoreTimings({})).toBe(false);
  db.close();
});

test("release timing evidence includes large-model operations and imported models", () => {
  const measures = contract.required.map(row => ({...row, value: 42}));
  expect(validCoreTimings({measures})).toBe(true);
  for (const name of ["large model open", "large model edit to visible", "large model reload", "IDF import to visible", "native Energy JSON import to visible", "gbXML import to visible"]) {
    expect(validCoreTimings({measures: measures.filter(row => row.name !== name)})).toBe(false);
  }
});
