import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import Ajv from "ajv";
import {csv} from "./acceptance/files.ts";

test("the numeric CSV contract agrees with a separate calendar and number oracle", () => {
  const fixture = JSON.parse(readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/📑️report/🧪️tests/🧫️fixtures/series-csv-rows.json", "utf8"));
  const schema = JSON.parse(readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/📑️report/🧪️tests/🧫️fixtures/series-csv-rows.schema.json", "utf8"));
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const db = new Database(":memory:");
  try {
    const row = db.query(`SELECT CAST(?1 AS TEXT) AS hour,
      date(?2, '+' || ?1 || ' hours') AS date,
      CAST((?1 % 24) + 1 AS TEXT) AS ending,
      CAST(round(?3, 3) AS TEXT) AS temperature`);
    for (const [index, hour, value] of [[1,0,fixture.firstTemperature],[2,24,fixture.lastTemperature]]) {
      const actual = row.get(hour, fixture.date, value) as {hour:string;date:string;ending:string;temperature:string};
      expect([actual.hour,actual.date,actual.ending,"0","0",actual.temperature]).toEqual(fixture.records[index]);
    }
    const header = 'Hour,Date,Hour ending,Heating load [W],Cooling load [W],"South,""A""\nUpper (#1): Air temperature [°C] · Hourly"';
    expect(csv(header + "\r\n" + fixture.records.slice(1).map((row:string[]) => row.join(",")).join("\r\n") + "\r\n")).toEqual(fixture.records);
  } finally { db.close(); }
});

test("series CSV writes generated data directly and escapes the header with the shared writer", async () => {
  const all = readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/📑️report/🦀️.rs", "utf8");
  const source = all.slice(all.indexOf("pub fn series_csv"), all.indexOf("fn escape"));
  expect(source.includes("push_csv_record(&mut out, &header)")).toBe(true);
  expect(source.includes("write!(out,")).toBe(true);
  expect(source.includes('out.push_str("\\r\\n")')).toBe(true);
  expect(source.includes("let mut row = vec!")).toBe(false);
  const Parser = (await import("web-tree-sitter")).default;
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//, "")));
  try {
    for (const body of [all, readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/📑️report/🧪️tests/🦀️.rs", "utf8")]) {
      const parsed = parser.parse(body);
      expect(parsed.rootNode.hasError()).toBe(false);
      parsed.delete();
    }
  } finally { parser.delete(); }
});
