import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { Database } from "bun:sqlite";
import Ajv2020 from "ajv/dist/2020.js";
import Parser from "web-tree-sitter";

const plugin = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin";
const witness = join(plugin, "🧵️instance/📄️docs/🦠️envelope/📥️staging/🦠️envelope-jobs");
const rows = JSON.parse(readFileSync(join(witness, "strict-witness.json"), "utf8"));
const schema = JSON.parse(readFileSync(join(witness, "strict-witness.schema.json"), "utf8"));
const ajv = new Ajv2020();
assert(ajv.validate(schema, rows), JSON.stringify(ajv.errors));
using database = new Database(":memory:");
const mismatches = database.query(`
  SELECT json_extract(value, '$.id') AS id
  FROM json_each(?)
  WHERE json_extract(value, '$.valid') <> (
    json_extract(value, '$.inspect') AND json_extract(value, '$.ready')
    AND json_extract(value, '$.same_epoch') AND json_extract(value, '$.same_incarnation')
    AND json_extract(value, '$.same_generation') AND json_extract(value, '$.same_revision')
    AND json_extract(value, '$.same_children') AND json_extract(value, '$.same_scope')
  )
`).all(JSON.stringify(rows));
assert.deepEqual(mismatches, []);

await Parser.init();
const parser = new Parser();
const grammars = dirname(Bun.resolveSync("tree-sitter-wasms/package.json", process.cwd()));
parser.setLanguage(await Parser.Language.load(join(grammars, "out", "tree-sitter-rust.wasm")));
const archivePath = join(plugin, "🗃️document/🗄️document-archive-load/🦀️.rs");
const archive = parser.parse(readFileSync(archivePath, "utf8")).rootNode;
const declaration = archive.descendantsOfType("struct_item").find(node => node.childForFieldName("name")?.text === "ActiveDocumentArchiveLoad");
const constructor = archive.descendantsOfType("function_item").find(node => node.childForFieldName("name")?.text === "new" && node.text.includes("inspection_epoch: 0"));
assert(declaration && !declaration.hasError() && declaration.text.includes("pub inspection_epoch: u64"), archivePath);
assert(constructor && !constructor.hasError(), archivePath);
for (const path of [
  join(witness, "🦀️.rs"),
  join(plugin, "⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/🦀️.rs"),
]) {
  assert(!parser.parse(readFileSync(path, "utf8")).rootNode.hasError(), path);
}
console.log(`${rows.length} archive witness cases agree with SQLite. The restored Rust sections parse.`);
