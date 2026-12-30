import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import Parser from "web-tree-sitter";
import { fileURLToPath } from "node:url";
const root=new URL("../../../../../../../",import.meta.url);
const source=await Bun.file(new URL("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🧩️plugins-chat/🦀️.rs",root)).text();
const cases=await Bun.file(new URL("native-group-failed-roster.cases.json",import.meta.url)).json();
await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(fileURLToPath(new URL("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm",root))));assert.equal(parser.parse(source)?.rootNode.hasError(),false);
const section=source.slice(source.indexOf("async fn poll_native_group_catalog"),source.indexOf("async fn apply_native_plugin_group"));
assert.match(section,/try_pin_current_native_extensions[\s\S]*native_store_roster_matches\(&store.records, publication.current_records\(\)\)[\s\S]*retained_plugin_groups.remove\(id\)[\s\S]*drop\(publication\)[\s\S]*apply_native_plugin_group/u);
assert.match(section,/store\.prepared\.iter\(\)\.find\([\s\S]*?PluginGroupMetadata::from_manifest\(&verified.entry\(\).manifest\)[\s\S]*?retained_plugin_groups.remove\(id\)/u);
const db=new Database(":memory:");try{const q=db.query(`with f as (select value id from json_each(?)), r as (select value id from json_each(?)), v as (select value id from json_each(?)) select id from f where id not in (select id from r union select id from v) order by id`);for(const row of cases){const proceed=!row.failed.length||(row.pinned&&JSON.stringify(row.staged)===JSON.stringify(row.current));const withdrawn=proceed&&row.failed.length?q.all(JSON.stringify(row.failed),JSON.stringify(row.resident),JSON.stringify(row.verified??[])).map((r:any)=>r.id):[];assert.equal(proceed,row.proceed,row.name);assert.deepEqual(withdrawn,row.withdraw,row.name)}console.log("Roster settlement source and SQLite passed",cases.length,"cases")}finally{db.close()}
