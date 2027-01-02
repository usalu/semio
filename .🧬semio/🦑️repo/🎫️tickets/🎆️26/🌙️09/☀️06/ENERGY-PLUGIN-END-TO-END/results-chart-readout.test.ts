import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";

type ClipCase = Readonly<{
  name: string;
  window: readonly [number, number];
  samples: readonly (readonly [number, number, number])[];
  points: readonly number[];
  hours: readonly number[];
}>;

test("the chart derives keyboard and hover dates from each exact visible point", async () => {
  const files = [
    "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📈️results/🦀️.rs",
    "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/📑️report/🦀️.rs",
    "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/📑️report/🧪️tests/🦀️.rs",
    "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/📑️report/🧪️tests/🧫️fixtures/chart-span.json",
    "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/📑️report/🧪️tests/🧫️fixtures/chart-span.schema.json"
  ];
  const sources = new Map<string, string>(await Promise.all(files.map(async path =>
    [path, await Bun.file(path).text()] as const)));

  const get = (suffix: string) => {
    const found = [...sources].find(([path]) => path.endsWith(suffix));
    if (found === undefined) throw new Error(`Missing mounted source ${suffix}`);
    return found[1];
  };
  const schema = JSON.parse(get("/chart-span.schema.json"));
  const fixture = JSON.parse(get("/chart-span.json")) as { cases: readonly ClipCase[] };
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const db = new Database(":memory:");
  try {
    const clip = db.query(`select max(value ->> 0, ?2) as hour, value ->> 2 as quantity
      from json_each(?1) where max(value ->> 0, ?2) < min((value ->> 0) + (value ->> 1), ?3)
      order by key`);
    for (const row of fixture.cases) {
      const shown = clip.all(JSON.stringify(row.samples), ...row.window) as { hour: number; quantity: number }[];
      expect(shown.map(point => point.hour)).toEqual(row.hours);
      expect(shown.map(point => point.quantity)).toEqual(row.points);
    }
    const counterexample = fixture.cases[0]!;
    const [start, end] = counterexample.window;
    const previous = counterexample.samples.filter(([first, count]) => first < end && first + count > start).map(([first]) => first);
    expect(previous).toEqual([0, 36, 40]);
    expect(counterexample.hours).toEqual([30, 40]);
  } finally { db.close(); }

  const report = get("/📑️report/🦀️.rs");
  const window = get("/📈️results/🦀️.rs");
  expect(report).toContain("(visible < end.min(first.saturating_add(*count))).then_some((visible, *value))");
  expect(report).toContain("}).unzip()");
  expect(window).toContain("let (drawn, hours) = report::series_chart");
  expect(window).toContain("hours.get(index).map_or_else(String::new, |hour| report::time_label");
  expect(window).not.toContain("first + count > start");
  const Parser = (await import("web-tree-sitter")).default;
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//, "")));
  try {
    for (const [path, content] of sources) {
      if (!path.endsWith(".rs")) continue;
      const tree = parser.parse(content);
      expect(tree.rootNode.hasError()).toBe(false);
      tree.delete();
    }
  } finally { parser.delete(); }
});
