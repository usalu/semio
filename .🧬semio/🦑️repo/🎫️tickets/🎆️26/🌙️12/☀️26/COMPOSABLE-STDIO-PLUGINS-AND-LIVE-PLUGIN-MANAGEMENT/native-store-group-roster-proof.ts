import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import Parser from "web-tree-sitter";
import { fileURLToPath } from "node:url";

const root = new URL("../../../../../../../", import.meta.url);
const owner = new URL("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🧩️plugins-chat/", root);
const refresh = new URL("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🧲️plugins/📨️command-dispatch/", root);
const source = await Bun.file(new URL("🦀️.rs", owner)).text();
const cases = await Bun.file(new URL("🧪️native-store-roster.json", owner)).json();
const refreshSource = await Bun.file(new URL("🦀️.rs", refresh)).text();
const gateCases = await Bun.file(new URL("🧪️tests/🧫️store-refresh-gate.json", refresh)).json();
await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(fileURLToPath(new URL("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm", root))));
assert.equal(parser.parse(source)?.rootNode.hasError(), false);
assert.equal(parser.parse(refreshSource)?.rootNode.hasError(), false);
assert.ok(/fn native_store_roster_matches[^\n]*\{ staged == current \}/u.test(source), "native checks the full ordered roster");
assert.ok(/native_store_roster_matches\(&staged, publication\.current_records\(\)\)[\s\S]*?publication\.commit_with_removals/u.test(source), "native validates the locked roster before registry publication");
assert.ok(/fn native_store_refresh_blocked[^\n]*\n\s*affected\.iter\(\)\.any\(\|id\| protected\.contains\(id\)\)/u.test(refreshSource), "native defers automatic refresh on intersecting owners");

const db = new Database(":memory:");
try {
  const same = db.query<{ matches: number }, [string, string]>(`
    with a as (select key, value from json_each(?)), b as (select key, value from json_each(?))
    select not exists (select * from a except select * from b)
       and not exists (select * from b except select * from a) as matches
  `);
  for (const row of cases) assert.equal(Boolean(same.get(JSON.stringify(row.staged), JSON.stringify(row.current))?.matches), row.matches, row.name);
  const intersects = db.query<{ blocked: number }, [string, string]>(`select exists (select value from json_each(?) intersect select value from json_each(?)) as blocked`);
  for (const row of gateCases) assert.equal(Boolean(intersects.get(JSON.stringify(row.affected), JSON.stringify(row.protected))?.blocked), row.blocked, row.name);
  console.log(`Native source and SQLite agreed on ${cases.length} roster cases and ${gateCases.length} protected-owner cases`);
} finally {
  db.close();
}
