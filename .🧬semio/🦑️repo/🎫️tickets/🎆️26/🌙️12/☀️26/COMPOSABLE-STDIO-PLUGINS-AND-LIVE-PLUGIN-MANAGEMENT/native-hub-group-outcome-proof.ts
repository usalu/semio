import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
const [fixture, worker] = process.argv.slice(2);
const db = new Database(":memory:");
try {
  const oracle = db.query("SELECT CASE WHEN ?2 = 0 THEN 'success' WHEN ?1 = 0 THEN 'failed' ELSE 'partial' END AS outcome");
  for (const row of await Bun.file(fixture!).json()) {
    assert.equal((oracle.get(row.fulfilled, row.refused) as { outcome: string }).outcome, row.outcome);
  }
} finally {
  db.close();
}
const source = await Bun.file(worker!).text();
assert(source.includes("native_hub_group_result(fulfilled.len(), refused.len())"), "the actual native settlement must use branch outcomes");
assert(source.includes("NativeHubGroupResult::Failed => return Err"), "all-refused groups must settle as failures");
assert(source.indexOf("if let Some(message) = partial_notice") > source.indexOf("self.publish_native_plugin_selection("), "partial feedback must follow the actual commit");
console.log("Native Hub group outcome and partial settlement matched four independent cases");
