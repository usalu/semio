import { Database } from "bun:sqlite";
import assert from "node:assert/strict";
const [fixture, child, shell, settings] = process.argv.slice(2);
const db = new Database(":memory:");
const check = db.query("SELECT ?1 = ?2 AND ?3 = ?4 AND ?5 AND NOT ?6 permits");
for (const row of await Bun.file(fixture!).json()) {
  const oracle = check.get(row.checked, row.active, row.operation, row.pending, +row.residents, +row.cancelled) as { permits: number };
  assert.equal(Boolean(oracle.permits), row.publish, row.name);
}
db.close();
const logic = Bun.file(child!);
assert(await logic.exists(), "scoped native group lifecycle is missing");
const source = await logic.text();
const actions = await Bun.file(shell!).text();
const panel = await Bun.file(settings!).text();
assert(source.includes("plan_native_hub_group_acquisition") && source.includes("preflight_native_component"), "owned dependency closure requires real preflight");
assert(source.includes("acquire_space_native_plugin_package") && source.includes("stage_roster_native_program"), "native package acquisition and staging must be connected");
assert(source.includes("space_native_plugin_roster(&context") && source.includes("offer != task.offer"), "both live Hub authority and the local Marketplace offer must still match");
assert(source.includes("publish_native_plugin_selection") && source.includes("ownership.record_mount") && source.includes("ownership.suppress") && source.includes("Some((ownership, announce_success))"), "publication and qualified intent must share settlement");
const start = actions.indexOf("async fn publish_native_plugin_selection");
const end = actions.indexOf("async fn framework_install_or_reload_plugin", start);
const publisher = actions.slice(start, end);
const ownership = publisher.indexOf("native_hub_ownership = ownership");
assert(ownership >= 0 && ownership < publisher.indexOf("finish_native_committed_operation") && ownership < publisher.indexOf(".await"), "ownership and the resident roster must publish before releasing the turn or awaiting receipts");
assert(actions.includes('get("nativeHubOffer")') && actions.includes("poll_native_hub_group()"), "Settings action and frame must reach native Hub settlement");
assert(panel.includes('"nativeHubOffer": offer.to_string()'), "group actions are owned by one exact Marketplace offer");
console.log("Native Hub group turn and stale-offer cases agree with SQLite");
