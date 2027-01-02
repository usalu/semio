import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";

test("surface export builds the published table directly from ordered owned rows", async () => {
  const fixture = await Bun.file("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧫️fixtures/🔣️.json").json();
  const columns = ["id", "name", "conductionLossKwh", "conductionGainKwh", "solarTransmittedKwh", "solarAbsorbedKwh"];
  expect(fixture.columns).toEqual(columns);
  using db = new Database(":memory:");
  const rows = db.query(`SELECT value ->> 'id' AS id, value ->> 'name' AS name,
    value ->> 'conductionLossKwh' AS loss, value ->> 'conductionGainKwh' AS gain,
    value ->> 'solarTransmittedKwh' AS transmitted, value ->> 'solarAbsorbedKwh' AS absorbed
    FROM json_each(?1) ORDER BY key`).all(JSON.stringify(fixture.surfaces));
  expect(rows).toEqual([
    { id: 1, name: 'South wall, "A"', loss: 412.5, gain: 3.25, transmitted: 0, absorbed: 120.75 },
    { id: 7, name: "Fenster Süd", loss: 88, gain: 0.5, transmitted: 901.125, absorbed: 40 },
  ]);
  const owner = await Bun.file("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📋️results-tables/🦀️.rs").text();
  const editor = await Bun.file("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔀️file-transfer/🦀️.rs").text();
  expect(owner).toContain("surface_table(rows: impl IntoIterator<Item = SurfaceRow>)");
  expect(owner).toContain("Cell::from(row.name)");
  expect(owner).toContain("surface_table(surfaces)");
  expect(editor).toContain("surface_table(results.rows().map(");
  expect(editor).toContain("serialize_tables(&tables())");
  const Parser = (await import("web-tree-sitter")).default;
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//, "")));
  try {
    for (const rust of [owner, editor, await Bun.file("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📋️results-tables/🧪️tests/🔬️unit/🦀️.rs").text()]) {
      const tree = parser.parse(rust);
      expect(tree.rootNode.hasError()).toBe(false);
      tree.delete();
    }
  } finally { parser.delete(); }
});
