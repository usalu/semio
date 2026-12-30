import { Database } from "bun:sqlite";
import assert from "node:assert/strict";
const [fixturePath, bridgePath, shellPath] = process.argv.slice(2);
const rows = await Bun.file(fixturePath!).json();
const database = new Database(":memory:");
const sizes = database.query("SELECT length(?1) = length('component') described, ?1 = 'component' prepared");
for (const row of rows) {
  const oracle = sizes.get(row.suffix) as { described: number; prepared: number };
  assert.deepEqual({ described: Boolean(oracle.described), prepared: Boolean(oracle.prepared) }, { described: row.described, prepared: row.prepared }, row.name);
}
database.close();
const bridge = await Bun.file(bridgePath!).text();
const shell = await Bun.file(shellPath!).text();
const description = bridge.slice(bridge.indexOf("pub fn describe_native_extension"), bridge.indexOf("pub fn prepare_native_extension"));
assert(description.includes("verify_extension_description") && !description.includes("std::fs::read(&component)"), "description must validate descriptors without reading component contents");
const worker = shell.slice(shell.indexOf("fn begin_native_group_catalog"), shell.indexOf("async fn poll_native_group_catalog"));
assert(worker.includes("describe_native_extension") && worker.includes("if preflight.contains("), "group worker must plan from descriptions");
assert(worker.indexOf("candidate.prepare()") > worker.indexOf("if preflight.contains("), "selection must precede component verification");
assert(shell.includes("native extension group candidate was not prepared"), "unprepared Store owners must not reach mounting");
console.log("Native Store description vectors agree with SQLite and the group worker verifies executable bytes only for selected candidates");
