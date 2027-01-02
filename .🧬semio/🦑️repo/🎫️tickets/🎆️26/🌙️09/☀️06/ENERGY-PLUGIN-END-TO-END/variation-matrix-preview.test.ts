import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import Ajv from "ajv";

const root = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📈️results";
const fixtureRoot = root + "/🧪️tests/🧫️fixtures/";
const fixture = JSON.parse(readFileSync(fixtureRoot + "variation-preview.json", "utf8"));

test("the variation rows match a localized SQLite enumeration", () => {
  const valid = new Ajv().compile(JSON.parse(readFileSync(fixtureRoot + "variation-preview.schema.json", "utf8")));
  expect(valid(fixture)).toBe(true);
  const db = new Database(":memory:");
  try {
    const enumerate = db.query(`SELECT CAST(value AS TEXT) AS value FROM json_each(?)
      ORDER BY CAST(key AS INTEGER)`);
    for (const preview of fixture.cases) {
      const numbers = preview.values.split(";").map((part: string) => Number(part.replace(",", ".")));
      const variants = numbers.every(Number.isFinite)
        ? enumerate.all(JSON.stringify(numbers)) as {value: string}[] : [];
      expect(preview.variantsEn).toEqual(variants.length === 0 ? [] :
        ["Baseline", ...variants.map(({value}) => "Building rotation " + value + " °")]);
      expect(preview.variantsDe).toEqual(variants.length === 0 ? [] :
        ["Ausgangsvariante", ...variants.map(({value}) => "Gebäudedrehung " + value.replace(".", ",") + " °")]);
      if (preview.count !== undefined) expect(preview.count).toBe(variants.length + 1);
      else {
        expect(preview.en).toBe("Input " + (preview.slot + 1) + ": A value is not a number.");
        expect(preview.de).toBe("Größe " + (preview.slot + 1) + ": Ein Wert ist keine Zahl.");
      }
    }
    const enumerateProduct = db.query(`WITH RECURSIVE products(axis, count) AS (
      VALUES (0, 1)
      UNION ALL
      SELECT axis + 1, count * json_extract(?, '$[' || axis || ']')
      FROM products WHERE axis < json_array_length(?)
    ) SELECT count + 1 AS count FROM products ORDER BY axis DESC LIMIT 1`);
    for (const product of fixture.products) {
      const axes = JSON.stringify(product.axes);
      expect(enumerateProduct.get(axes, axes)).toEqual({count: product.count});
    }
  } finally { db.close(); }
});

test("only admitted plans show a baseline and their ordered solver settings", async () => {
  const source = readFileSync(root + "/🔎️variation-preview/🦀️.rs", "utf8");
  expect(source).toMatch(/if faults\.is_empty\(\) \{[\s\S]*expand\(&axes\)[\s\S]*variation_label\(catalog, settings, locale\)/u);
  expect(source).toContain('line(&format!("variation.preview.{index}"), text)?');
  expect(source.includes("drafts.iter().enumerate().filter_map")).toBe(true);
  expect(source.includes("parameter.needs_target()")).toBe(true);
  const Parser = (await import("web-tree-sitter")).default;
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//, "")));
  try {
    for (const body of [source, readFileSync(root + "/🧪️tests/🔬️unit/🦀️.rs", "utf8")]) {
      const tree = parser.parse(body);
      expect(tree.rootNode.hasError()).toBe(false);
      tree.delete();
    }
  } finally { parser.delete(); }
});
