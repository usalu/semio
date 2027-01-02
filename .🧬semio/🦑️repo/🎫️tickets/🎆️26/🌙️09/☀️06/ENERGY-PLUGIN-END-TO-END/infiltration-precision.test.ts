import {test, expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./infiltration-precision.fixture.json";
const base = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/";
test("infiltration flow input uses its schema step", async () => {
  const panel = await Bun.file(base+"✏️editor/📌️panels/🔍️inspection/🦀️.rs").text();
  const schema = await Bun.file(base+"🧬️schema/🧬️mutations/💨️infiltration/🌫️change-flow-per-exterior-area/🧬️schema/🔣️.json").json();
  const match = panel.match(/let step = if field == "flowPerExteriorAreaM3SM2" \{ ([0-9.eE+-]+) \} else \{ 0\.01 \};/);
  expect(match).not.toBeNull();
  expect(Number(match![1])).toBe(schema.properties.newFlowPerExteriorAreaM3SM2["x-semio-ui"].step);
  expect(Number(match![1])).toBe(fixture.siStep);
  expect(panel).toContain("Some(dimension) => unit_row(&suffix, &label, dimension, value, step,");
});
test("independent physical reference and nudge", () => {
  const db = new Database(":memory:");
  const row = db.query("SELECT (?1*?1*?1)/(60*?1*?1) AS factor, ?2/?3 AS shown, ?2+?4 AS nudged").get(fixture.metresPerFoot, fixture.siValue, fixture.ipPerSi, fixture.siStep) as any;
  expect(row.factor).toBeCloseTo(fixture.ipPerSi, 14);
  expect(row.shown).toBeCloseTo(fixture.ipShown, 7);
  expect(row.nudged).toBeCloseTo(0.00020777777777777777, 14);
  expect(10**Math.floor(Math.log10(fixture.siStep/fixture.ipPerSi))).toBe(fixture.ipStep);
  expect(Number(row.shown.toPrecision(7))).toBe(fixture.ipShown);
  db.close();
});

test("mounted panel and native law parse", async () => {
  const Parser = (await import("web-tree-sitter")).default;
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//, "")));
  for (const suffix of ["✏️editor/📌️panels/🔍️inspection/🦀️.rs", "✏️editor/📌️panels/🔍️inspection/🧪️tests/🔬️unit/🦀️.rs"]) {
    const tree = parser.parse(await Bun.file(base+suffix).text());
    expect(tree.rootNode.hasError()).toBe(false);
    tree.delete();
  }
  parser.delete();
});
