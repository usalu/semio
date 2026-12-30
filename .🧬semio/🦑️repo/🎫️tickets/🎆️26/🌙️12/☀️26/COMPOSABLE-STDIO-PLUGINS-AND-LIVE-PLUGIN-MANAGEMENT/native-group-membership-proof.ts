import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { Database } from "bun:sqlite";
import Parser from "web-tree-sitter";

const workspace=new URL("../../../../../../../",import.meta.url);
const action=new URL("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🧩️plugins-chat/🦀️.rs",workspace);
const component=new URL("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🧲️plugins/🧬️component/🦀️.rs",workspace);
const cases=JSON.parse(await readFile(new URL("🧪️membership.json",component),"utf8"));
const database=new Database(":memory:");
const tagged=database.query<{id:string},[string,string,string,boolean]>(`
  with catalog as (select value ->> 0 as id, value -> 1 as tags from json_each(?1)),
  resident as (select value ->> 0 as id, value -> 1 as tags from json_each(?2)),
  members as (select id from catalog union select id from resident where ?4)
  select members.id from members left join catalog using (id) left join resident using (id)
  where exists (select 1 from json_each(coalesce(resident.tags,catalog.tags)) where value=?3)
  order by members.id
`);
try {
  for (const row of cases) {
    const list=(catalog:unknown)=>tagged.all(JSON.stringify(catalog),JSON.stringify(row.resident),row.tag,row.unloading).map(item=>item.id);
    assert.deepEqual(list(row.before),row.prior,row.name);
    assert.deepEqual(list(row.after),row.current,row.name);
    assert.equal(JSON.stringify(list(row.before))===JSON.stringify(list(row.after)),row.stable,row.name);
  }
} finally {database.close();}
const [shell,model]=await Promise.all([readFile(action,"utf8"),readFile(component,"utf8")]);
await Parser.init();
const parser=new Parser();
parser.setLanguage(await Parser.Language.load(fileURLToPath(new URL("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm",workspace))));
const actionTree = parser.parse(shell);
const modelTree = parser.parse(model);
assert(actionTree && !actionTree.rootNode.hasError());
assert(modelTree && !modelTree.rootNode.hasError());
const methods = actionTree.rootNode.descendantsOfType("function_item");
function methodCalls(name: string, operation: string) {
  const definition = methods.find(method => method.childForFieldName("name")?.text === name);
  assert(definition, "Native group operation is missing: " + name);
  return definition.descendantsOfType("call_expression")
    .filter(call => call.childForFieldName("function")?.text.split("::").at(-1) === operation)
    .map(call => call.childForFieldName("arguments")?.namedChildren.map(argument => argument.text) ?? []);
}
assert.equal(methodCalls("native_selected_group_members", "source_plugin_group_ids")[0]?.at(-1), "unloading");
assert.equal(methodCalls("apply_native_plugin_selection", "native_selected_group_members")[0]?.at(-1), "unloading");
assert.equal(methodCalls("poll_native_plugin_reload", "native_selected_group_members")[0]?.at(-1), "task.unloading");
const admission = methodCalls("poll_native_plugin_reload", "native_reload_can_publish")[0];
for (const guard of ["group_current", "authority"]) assert(admission?.[2]?.includes(guard));
console.log("Verified " + cases.length + " native tag membership cases against SQLite and checked the worker and publication wiring");
