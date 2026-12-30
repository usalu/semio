import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { Database } from "bun:sqlite";
import { stagePluginReplacements } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/plugin-reload.ts";
import cases from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/plugin-reload-progress.cases.json" with { type: "json" };

const db = new Database(":memory:");
db.exec("CREATE TABLE selected(id TEXT); CREATE TABLE resident(id TEXT); CREATE TABLE dependency(owner TEXT, id TEXT); CREATE TABLE prepared(ordinal INTEGER, id TEXT);");
const countNeeded = db.query([
  "WITH staged(id) AS (SELECT id FROM selected UNION",
  "SELECT d.id FROM dependency d JOIN prepared p ON p.id = d.owner",
  "WHERE p.ordinal <= ? AND NOT EXISTS (SELECT 1 FROM resident r WHERE r.id = d.id))",
  "SELECT COUNT(*) AS total FROM staged",
].join(" "));
for (const row of cases) {
  db.exec("DELETE FROM selected; DELETE FROM resident; DELETE FROM dependency; DELETE FROM prepared;");
  for (const id of row.selected) db.run("INSERT INTO selected VALUES (?)", [id]);
  for (const id of row.resident ?? []) db.run("INSERT INTO resident VALUES (?)", [id]);
  const dependencies = new Map(Object.entries(row.dependencies));
  for (const [owner, ids] of dependencies) for (const id of ids) db.run("INSERT INTO dependency VALUES (?,?)", [owner, id]);
  for (const [index, id] of row.prepared.entries()) db.run("INSERT INTO prepared VALUES (?,?)", [index + 1, id]);
  const measured: Array<readonly [number, number]> = [];
  const lease = await stagePluginReplacements(row.selected, {
    async prepare(id) { return {generationId: "fixture", bridge: id, dependencies: dependencies.get(id), publish: () => id, async dispose() {}}; },
    publishBatch: ordered => ordered.map(({ replacement }) => replacement.publish()),
    replace: () => undefined,
    async dispose() {},
    release() {},
    report(error) { throw error; },
    progress: (complete, total) => measured.push([complete, total]),
  }, new AbortController().signal, new Set(row.resident ?? []));
  assert.deepEqual(lease.ids, row.prepared, row.name);
  const expected = row.progress.map(([complete]) => [complete, (countNeeded.get(complete) as {total: number}).total]);
  assert.deepEqual(measured, expected, row.name);
  assert.deepEqual(measured, row.progress, row.name);
  lease.cancel();
}
db.close();

const actions = await readFile("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🧩️plugins-chat/🦀️.rs", "utf8");
const poll = actions.slice(actions.indexOf("pub async fn poll_browser_plugin_reload"), actions.indexOf("fn reload_blocked_owners"));
assert(poll.includes("js_plugin_reload_progress(&task.operation)"));
assert(poll.includes("install.progress = Some(progress)"));
console.log("PASS actual staging progress against SQLite and the Rust shell progress source seam");
