import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { Database } from "bun:sqlite";

const root = new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/", import.meta.url);
const tests = new URL("🧾️frame-transaction/🧪️tests/", root);
const fixture = await readFile(new URL("🔣️.csv", tests), "utf8");
const source = await readFile(new URL("🧊️renderer/🧾️frame-build/🧮️frame-transaction/🦀️.rs", root), "utf8");
const test = await readFile(new URL("🦀️.rs", tests), "utf8");
const db = new Database(":memory:");
try {
  const expected = db.query("SELECT CASE WHEN ? = 1 THEN 'superseded' ELSE 'pending' END AS outcome");
  for (const row of fixture.trim().split(/\r?\n/u).slice(1)) {
    const [available, first, before, after] = row.split(",");
    assert.equal(Number(available) + Number(first), 1);
    const { outcome } = expected.get(Number(first)) as { outcome: string };
    assert.deepEqual([before, after], [outcome, outcome]);
  }
} finally {
  db.close();
}

const section = (pattern: RegExp) => {
  const part = source.match(pattern)?.[0];
  assert.ok(part, "The production definition must be present");
  return part;
};
const rust = [
  "extern crate self as semio_framework_trace;",
  "pub struct OperationId(pub u64); pub struct Generation(pub u64);",
  "mod semio_framework_job { pub fn runtime_diagnostics_enabled() -> bool { false } }",
  "mod semio_renderer_wgpu_host_base { pub fn log_debug_diagnostic(_: &str) {} }",
  "enum AppFrameTransactionStep { Superseded, Pending }",
  section(/#\[derive\(Clone, Copy, Debug, PartialEq, Eq\)\]\s*enum AppFrameTransactionPhase \{[\s\S]*?\n\}/u),
  "struct FrameTransaction { generation: Generation, phase: AppFrameTransactionPhase }",
  "impl FrameTransaction {",
  "fn new(_: (), _: OperationId, generation: Generation, _: ()) -> Self { Self { generation, phase: AppFrameTransactionPhase::SceneCamera } }",
  section(/    pub\(super\) fn superseded[\s\S]*?\n    \}/u).replace("pub(super) ", ""),
  section(/    pub\(super\) fn retained_outcome[\s\S]*?\n    \}/u).replace("pub(super) ", ""),
  "}",
  "mod tests {",
  test.replace('include_str!("🔣️.csv")', () => JSON.stringify(fixture)),
  "}",
];
await writeFile(new URL("🗑️generated/fem-wgpu-supersession-law.rs", import.meta.url), rust.join("\n"));
