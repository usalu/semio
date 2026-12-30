import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import { Database } from "bun:sqlite";
import Ajv2020 from "ajv/dist/2020";
import { validateJsonSchemaSubset } from "@semio-tech/schema-validator-ts";
const root = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🧩️plugins-chat";
const source = readFileSync(`${root}/🦀️.rs`, "utf8");
const cases = JSON.parse(readFileSync(`${root}/🧪️browser-snapshot-cancel.json`, "utf8")) as { name: string; cancelled: boolean; scopeChanged: boolean; invalidate: boolean; withdrawn: boolean }[];
const schema = JSON.parse(readFileSync(`${root}/🧪️browser-snapshot-cancel.schema.json`, "utf8"));
assert.equal(new Ajv2020({ strict: true }).validate(schema, cases), true);
assert.deepEqual(validateJsonSchemaSubset(schema, cases), []);
const poll = source.slice(source.indexOf("pub async fn poll_browser_plugin_reload"), source.indexOf("/// 🚧️ Identifies current owners"));
assert.equal((poll.match(/browser_reload_invalidates_snapshot\(cancelled\)/g) ?? []).length, 2);
assert.match(source, /fn browser_reload_invalidates_snapshot\(cancelled: bool\) -> bool \{\s*!cancelled\s*\}/);
const scopeChange = source.slice(source.indexOf("fn apply_browser_hub_scope_change"), source.indexOf("/// 📇️ Refreshes the separately"));
assert.match(scopeChange, /take_host_hub_plugin_scope_change\(\)[\s\S]*browser_hub_snapshot = None/);
const pump = readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/🎬️shell-actions/🦀️.rs", "utf8");
assert.match(pump, /poll_browser_hub_plugins\(\) \| self\.as_actions\(\)\.poll_browser_plugin_reload\(\)\.await/);
const db = new Database(":memory:");
try { for (const row of cases) {
  assert.equal((db.query("SELECT NOT ? AS invalidate").get(Number(row.cancelled)) as { invalidate: number }).invalidate === 1, row.invalidate, row.name);
  assert.equal((db.query("SELECT ?1 OR NOT ?2 AS withdrawn").get(Number(row.scopeChanged), Number(row.cancelled)) as { withdrawn: number }).withdrawn === 1, row.withdrawn, row.name);
} }
finally { db.close(); }
console.log("Cancellation snapshot source law matches SQLite portable cases");
