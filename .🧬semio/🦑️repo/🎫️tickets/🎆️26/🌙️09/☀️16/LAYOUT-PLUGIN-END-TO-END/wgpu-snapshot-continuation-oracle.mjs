import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { Database } from "bun:sqlite";

const root = new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/", import.meta.url);
const { snapshotContinuation } = JSON.parse(readFileSync(new URL("🧪️tests/🧫️fixtures/🚦️frame-demand-and-traces/🔣️.json", root), "utf8"));
const database = new Database(":memory:");
try {
  const solve = database.query("SELECT $host OR $sink OR ($input AND NOT $waiting) AS wake, $input AS build");
  for (const row of snapshotContinuation) {
    assert.deepEqual(solve.get({ $host: Number(row.host), $sink: Number(row.sink), $input: Number(row.input), $waiting: Number(row.waiting) }), { wake: Number(row.wake), build: Number(row.build) }, row.name);
  }
  const worker = readFileSync(new URL("🎯️targets/🧊️wgpu/🌐️browser-worker/🦀️.rs", root), "utf8");
  const host = readFileSync(new URL("🎯️targets/🧊️wgpu/🪟️winit-app/🎞️frame-generation-and-os-host/🦀️.rs", root), "utf8");
  assert.ok(worker.includes("snapshot_pending ||"), "snapshot publication must independently request continuation");
  assert.ok(worker.includes("!host.snapshot_sink.original_event_terminal_is_empty()"), "retained sink phases must continue as well");
  assert.ok(host.includes("if build_demand") && host.includes("else if demand.snapshot_retained"), "snapshot-only ticks must skip new builds");
} finally {
  database.close();
}
console.log("6 snapshot continuation cases matched SQLite and the mounted route source");
