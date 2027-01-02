import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";

const saveFile = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any//🚪️io/📤️export/⚡️idf/🦀️.rs";
const fixture = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any//🚪️io/🧪️tests/🔬️round-trip/natural-idf-save.json";
const editorFile = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any//✏️editor/🖥️editor-impl/🦀️.rs";

test("natural IDF save follows its loss boundary and explicit export retains notices", async () => {
  const cases = (await Bun.file(fixture).json()) as { name: string; weather: string; multiplier: number; expected: string | null }[];
  const db = new Database(":memory:");
  try {
    const refusal = db.query("SELECT CASE WHEN ?1 != 'none' THEN 'links' WHEN ?2 > 1 THEN 'settings' END AS reason");
    for (const row of cases) expect(refusal.get(row.weather, row.multiplier)).toEqual({ reason: row.expected });
  } finally { db.close(); }
  const encoder = await Bun.file(saveFile).text();
  const natural = encoder.split("pub fn serialize_bytes(", 2)[1]?.split("/// 🌉️", 1)[0] ?? "";
  expect(natural).toContain("snapshot.weather_link.get().is_some()");
  expect(natural).toContain("snapshot.portable_weather.get().is_some()");
  expect(natural).toContain("snapshot.referenced_model.get().is_some()");
  expect(natural).toContain("!document.notices.is_empty()");
  expect(natural.indexOf("!document.notices.is_empty()")).toBeLessThan(natural.indexOf("write_document(&document.value)"));
  expect(encoder).toContain("Ok(Noticed { value: text, notices: document.notices })");
  expect(await Bun.file(editorFile).text()).toContain("export::idf::serialize_bytes(snapshot)");

  const Parser = (await import("web-tree-sitter")).default;
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//, "")));
  try {
    for (const source of [encoder, await Bun.file("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any//🚪️io/🧪️tests/🔬️round-trip/🦀️.rs").text()]) {
      const tree = parser.parse(source);
      expect(tree.rootNode.hasError()).toBe(false);
      tree.delete();
    }
  } finally { parser.delete(); }
});
