import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./retained-emission-incarnation.json" with { type: "json" };
import Parser from "web-tree-sitter";
const base = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/";
const root = process.env.SEMIO_EMISSION_SOURCE_ROOT || ".";
const emission = base + "🧵️retained-command/🔄️full-operation/📥️emission/🦀️.rs";
const owner = base + "🧵️retained-command/🔄️full-operation/🦀️.rs";
const publication = base + "🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs";
const read = (p: string) => Bun.file(root + "/" + p).text();
function nodes(n: any, pred: (n: any) => boolean): any[] {
  return [...(pred(n) ? [n] : []), ...n.namedChildren.flatMap((c: any) => nodes(c, pred))];
}
test("every mounted emission starts without a publication receipt", async () => {
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
  const parsed = parser.parse(await read(emission)).rootNode;
  expect(parsed.hasError()).toBe(false);
  for (const name of fixture.constructors) {
    const functions = nodes(parsed, n => n.type === "function_item" && n.childForFieldName("name")?.text === name);
    expect(functions).toHaveLength(1);
    const constructors = nodes(functions[0], n => n.type === "struct_expression" && n.namedChildren[0]?.text === "Self");
    expect(constructors).toHaveLength(1);
    const fields = nodes(constructors[0], n => n.type === "field_initializer");
    for (const field of fixture.fields) {
      const match = fields.filter(n => n.text.split(":")[0].trim() === field);
      expect(match).toHaveLength(1);
      expect(match[0].text.replace(/\s/g, "")).toBe(field + ":None");
    }
  }
  const definition = await read(owner), commit = await read(publication);
  for (const field of fixture.fields) {
    expect(definition).toContain("pub " + field + ": Option<u64>");
    expect(commit).toMatch(new RegExp("mounted\\." + field + "\\s*=\\s*Some\\(incarnation\\)"));
  }
});
test("neutral publication states match an independent SQLite decision", () => {
  const db = new Database(":memory:");
  const q = db.query("SELECT CASE WHEN ?3 AND ((?1 IS NULL) != (?2 IS NULL)) THEN coalesce(?1, ?2) ELSE NULL END AS receipt");
  for (const row of fixture.cases)
    expect((q.get(row.genesis, row.archive, row.published ? 1 : 0) as any).receipt).toBe(row.receipt);
  db.close();
});
