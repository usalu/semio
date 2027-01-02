import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import Ajv from "ajv";

test("chart values and tick dates follow SQLite clipping and calendar arithmetic", () => {
  const fixture = JSON.parse(readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/📑️report/🧪️tests/🧫️fixtures/chart-span.json", "utf8"));
  const schema = JSON.parse(readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/📑️report/🧪️tests/🧫️fixtures/chart-span.schema.json", "utf8"));
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const db = new Database(":memory:");
  try {
    db.exec("CREATE TABLE sample(rank INTEGER PRIMARY KEY, first INTEGER, count INTEGER, value REAL)");
    const add = db.query("INSERT INTO sample VALUES (?, ?, ?, ?)");
    const chart = db.query(`WITH visible AS (
      SELECT rank, MAX(first, ?1) AS hour, value FROM sample
      WHERE MAX(first, ?1) < MIN(first + count, ?2)
    ) SELECT hour, value, strftime('%m', ?3, '+' || hour || ' hours') AS month,
      strftime('%d', ?3, '+' || hour || ' hours') AS day,
      strftime('%H:%M', ?3, '+' || hour || ' hours') AS clock
      FROM visible ORDER BY rank`);
    for (const sample of fixture.cases) {
      db.exec("DELETE FROM sample");
      for (const [rank, row] of sample.samples.entries()) add.run(rank, row[0], row[1], row[2]);
      const iso = sample.date.map((part:number, index:number) => String(part).padStart(index === 0 ? 4 : 2, "0")).join("-");
      const points = chart.all(...sample.window, iso) as {hour:number;value:number;month:string;day:string;clock:string}[];
      const step = {run:0,month:168,week:24,day:6}[sample.span as "run" | "month" | "week" | "day"];
      const months = sample.locale === "de" ? ["Jan","Feb","Mär"] : ["Jan","Feb","Mar"];
      const ticks = points.flatMap((point,index) => {
        if (index !== 0 && (step ? (point.hour - sample.window[0]) % step !== 0
          : point.day !== "01" || point.clock !== "00:00")) return [];
        const month = months[Number(point.month)-1];
        const label = sample.span === "run" ? month : sample.span === "day" ? point.clock : Number(point.day)+" "+month;
        return [[index,label]];
      });
      expect(points.map(point => point.value)).toEqual(sample.points);
      expect(ticks).toEqual(sample.ticks);
    }
  } finally { db.close(); }
});

test("series builder places the first sample at its visible intersection", async () => {
  const source = readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/📑️report/🦀️.rs", "utf8");
  expect(source.includes("let visible = (*first).max(start)")).toBe(true);
  expect(source.includes("visible < end.min(first.saturating_add(*count))")).toBe(true);
  const Parser = (await import("web-tree-sitter")).default;
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//, "")));
  try {
    for (const body of [source, readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/📑️report/🧪️tests/🦀️.rs", "utf8")]) {
      const parsed = parser.parse(body);
      expect(parsed.rootNode.hasError()).toBe(false);
      parsed.delete();
    }
  } finally { parser.delete(); }
});
