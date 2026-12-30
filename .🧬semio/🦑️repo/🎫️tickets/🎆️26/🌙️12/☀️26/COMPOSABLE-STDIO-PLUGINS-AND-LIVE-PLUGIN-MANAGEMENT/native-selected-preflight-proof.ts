import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import Parser from "web-tree-sitter";
import { fileURLToPath } from "node:url";

const root = new URL("../../../../../../../", import.meta.url);
const source = await Bun.file(new URL("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🧩️plugins-chat/🦀️.rs", root)).text();
const catalogue = await Bun.file(new URL("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🧲️plugins/🧬️component/🦀️.rs", root)).text();
const cases = await Bun.file(new URL("native-selected-preflight.cases.json", import.meta.url)).json();
const begin = source.slice(source.indexOf("fn begin_native_group_catalog("), source.indexOf("async fn poll_native_group_catalog("));
assert.match(begin, /describe_native_extension\(&store_root, record\)[\s\S]*?native_store_preflight_ids\([\s\S]*?candidate\.entry\(\)\.preflight_native_component/u);
assert.match(begin, /for \(id, candidate\) in described \{\s*if preflight\.contains\(&id\) \{/u);
assert.match(source, /fn native_store_preflight_ids[\s\S]*?native_plugin_load_plan\(entries, residents, selected, reloading\)[\s\S]*?native_plugin_load_closure[\s\S]*?!resident\.contains\(id.as_str\(\)\) \|\| reloading && selected\.contains\(id\)/u);
assert.match(source, /affected\.extend\(native_plugin_load_closure\(&before, &graph\)\)[\s\S]*?affected_residents_match\(&task.residents, &self.plugins.plugins, &affected/u);
assert.match(source, /native_plugin_load_plan\(&entries, &self\.plugins\.plugins, &ids, reloading\)/u);
assert.match(source, /worker_prepared\.iter\(\)\.any[\s\S]*?native_catalog_entry_matches\(candidate\.entry\(\), entry\)/u);
assert.match(source, /store_catalog\.records, publication\.current_records\(\)/u);
assert.match(catalogue, /pub catalog_entries: Vec<ProgramBridgeEntry>/u);

const db = new Database(":memory:");
try {
  const expected = db.query(`with recursive
    member as (select value id from json_each(?1)),
    resident as (select key id, value dependencies from json_each(?3)),
    plan as (
      select * from resident where ?5 = 0 or id not in (select id from member)
      union all
      select key, value from json_each(?2)
      where key not in (select id from resident)
         or (?5 = 1 and key in (select id from member))
    ),
    closure as (
      select id from member
      union
      select dependency.value from closure join plan using (id), json_each(plan.dependencies) dependency
    )
    select id from closure
    where ?6 = 0 and id in (select value from json_each(?4))
      and (id not in (select id from resident) or (?5 = 1 and id in (select id from member)))
    order by id`);
  for (const row of cases) {
    const observed = expected.all(JSON.stringify(row.selected), JSON.stringify(row.source), JSON.stringify(row.resident), JSON.stringify(row.store), +(row.operation === "reload" || row.operation === "direct"), +(row.operation === "unload")) as { id: string }[];
    assert.deepEqual(observed.map(item => item.id), row.expected, row.name);
  }
  const tenure = db.query(`with recursive graph as (select key id, value dependencies from json_each(?1)),
    affected as (select value id from json_each(?2) union
      select dependency.value from affected join graph using (id), json_each(graph.dependencies) dependency)
    select not exists(select 1 from affected
      where json_extract(?3, '$.' || id) is not json_extract(?4, '$.' || id)) as current`);
  const tenureCases = await Bun.file(new URL("native-selected-preflight-tenure.cases.json", import.meta.url)).json();
  for (const row of tenureCases) {
    const observed = tenure.get(JSON.stringify(row.graph), JSON.stringify(row.selected), JSON.stringify(row.before), JSON.stringify(row.after)) as { current: number };
    assert.equal(Boolean(observed.current), row.current, row.name);
  }
} finally {
  db.close();
}

await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(fileURLToPath(new URL("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm", root))));
for (const input of [source, catalogue]) assert.equal(parser.parse(input)?.rootNode.hasError(), false);
console.log("Native selected preflight source and SQLite passed", cases.length, "cases");
