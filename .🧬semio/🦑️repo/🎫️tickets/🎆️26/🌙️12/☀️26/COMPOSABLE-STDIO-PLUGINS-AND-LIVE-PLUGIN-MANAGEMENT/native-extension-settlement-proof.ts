import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { Database } from "bun:sqlite";
import Parser from "web-tree-sitter";
import cases from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🧪️tests/🧩️extension-splice/🔣️activation-settlement.json" with { type: "json" };

const root = new URL("../../../../../../../", import.meta.url);
const bridge = new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/", import.meta.url);
const splice = await readFile(new URL("🧩️extension-splice/🦀️.rs", bridge), "utf8");
const invoke = await readFile(new URL("🔀️extension-invoke/🦀️.rs", bridge), "utf8");
await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(fileURLToPath(new URL("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm", root))));
for (const source of [splice, invoke]) assert.equal(parser.parse(source)?.rootNode.hasError(), false);

const db = new Database(":memory:");
try {
  db.exec("create table registry (tenure text not null, instance integer, enabled integer not null)");
  const seed = db.query("insert into registry values (?, ?, ?)");
  const publish = db.query("update registry set instance = 101 where tenure = 'same' and instance is ? and enabled = 1 returning instance");
  for (const row of cases) {
    db.exec("delete from registry");
    if (row.current !== "absent") seed.run(row.current, row.instance, Number(row.enabled));
    assert.equal(publish.get(row.previous) !== null, row.admit, row.name);
  }
  assert.match(splice, /if !can_settle_activation[\s\S]*?\.instance = Some\(instance\)/u);
  assert.match(splice, /finish_activation\(admitted, entry\.clone\(\), instance, retire_extension_instance\)/u);
  assert.ok(/render\(extension, props\)\.await[\s\S]*?witnesses\.push[\s\S]*?if !current\(&witnesses\)[\s\S]*?rollback_extension_splices\(nodes/u.test(splice), "splice rolls back when any awaited witness is no longer current");
  assert.ok(/fn rollback_extension_splices[^\n]*\n\s*nodes\.truncate\(original_len\)/u.test(splice), "rollback restores the original record count");
  assert.ok(/answer_extension_request\([^\n]*\)\.await;\s*(?:let mut )?answer = guard_extension_answer\(extension_splice::extension_result_is_current/u.test(invoke), "invoke checks registration after awaiting the response");
  assert.ok(/guard_extension_answer[\s\S]*?settle_extension_answer\(answer/u.test(invoke), "invoke checks registration before settling the response");
  console.log(`Rust source and SQLite agreed on ${cases.length} extension activation tenure cases`);
} finally {
  db.close();
}
