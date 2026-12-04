import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { Database } from "bun:sqlite";

const root = new URL("../../../../../../../", import.meta.url);
const engine = new URL("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/", root);
const staging = new URL("🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/", engine);
const read = (url: URL) => readFile(url, "utf8");
const rows = JSON.parse(await read(new URL("🧪️tests/🧫️fixtures/🫀️settle-pump/🧫️refresh-custody.json", engine)));
using database = new Database(":memory:");
const reference = database.query(`
  SELECT CASE CASE WHEN ? THEN 0 ELSE max(CASE value WHEN 'full' THEN 2 WHEN 'partial' THEN 1 ELSE 0 END) END
      WHEN 2 THEN 'full' WHEN 1 THEN 'partial' ELSE 'none' END AS scope
  FROM json_each(?)
`);
for (const row of rows) {
  const result = reference.get(Number(row.synchronous ?? false), JSON.stringify(row.during)) as { scope: string };
  assert.equal(result.scope, row.next, row.id);
}
const detached = await read(new URL("🖐️pointer/⌨️keyboard-and-palette/🔁️deferred-menus/🦀️.rs", staging));
const apply = await read(new URL("🪝️window-actions/🧩️session-and-topology/🦀️.rs", staging));
assert.ok(/let scope = self\.settle\.take_owed_refresh\(\);[\s\S]*rendering = Some\(\(scope, ShellDetached::spawn/u.test(detached), "the detached read claims and retains its exact scope");
assert.match(detached, /refresh_ui_rendered\(scope, Some\(rendered\)\)/u);
assert.match(detached, /refresh_ui_rendered\(scope, Some\(rendered\)\)[\s\S]*?if self\.settle\.owed_refresh_scope\.asks_for_nothing\(\) \{\s*return;\s*\}\s*\}[\s\S]*?let scope = self\.settle\.take_owed_refresh\(\);/u, "applying a completed read admits one owed successor in the same settle step");
assert.ok(/let armed_work = [\s\S]*?settle_pump\.rendering\.is_some\(\);/u.test(detached), "the detached read continues to owe settle work");
const detachedApply = apply.split("pub async fn refresh_ui_rendered")[1];
assert.ok(detachedApply);
assert.doesNotMatch(detachedApply.split("let Some(session)")[0], /owed_refresh_scope|take_owed_refresh/u);
const synchronousApply = apply.split("pub async fn refresh_ui(")[1]?.split("pub async fn refresh_ui_rendered")[0];
assert.ok(synchronousApply && /settle_pump\.rendering\.as_mut\(\)[\s\S]*core::mem::replace\(scope, UiDirtyScope::None\)[\s\S]*merged_with\(pending\)/u.test(synchronousApply), "a synchronous refresh claims older detached bodies without discarding catalogue custody");
console.log(`${rows.length} refresh custody cases agree with SQLite`);
const deferredRows = JSON.parse(await read(new URL("🧪️tests/🧫️fixtures/🫀️settle-pump/🧫️resample-settle.json", engine)));
const latch = database.query("SELECT CASE WHEN ? OR ? THEN 1 ELSE 0 END AS settles");
for (const row of deferredRows) {
  const result = latch.get(Number(row.initial), Number(row.afterSync)) as { settles: number };
  assert.equal(result.settles, row.settles, row.id);
}
const renderer = new URL("🎯️targets/🧊️wgpu/🧊️renderer/", engine);
const deferred = await read(new URL("🛎️frame-actions/🦀️.rs", renderer));
const wasm = await read(new URL("🛎️frame-actions/🔁️runtime-apply/🦀️.rs", renderer));
const native = await read(new URL("📮️mailbox-impl/⏳️pending-work-deadlines-and-spawns/🦀️.rs", renderer));
assert.ok(/pub fn observe_pending_settle[\s\S]*?self\.phase <= 3/u.test(deferred), "one frame retains the settle-work limit");
for (const source of [wasm, native]) assert.ok(source.includes("observe_pending_settle"), "the dispatch route uses the returned shell's demand");
console.log(`${deferredRows.length} settle resampling cases agree with SQLite`);
const order = (await read(new URL("🎯️targets/🧊️wgpu/🧾️frame-transaction/🧪️tests/🧫️deferred-admission.csv", engine))).trim().split(/\r?\n/u).slice(1);
const transition = database.query("SELECT CASE WHEN ? THEN 'scene-camera' ELSE '' END AS next, CASE WHEN ? THEN 'pending' ELSE 'superseded' END AS status");
for (const row of order) {
  const [available, next, status] = row.split(",");
  assert.deepEqual(transition.get(Number(available === "true"), Number(available === "true")), { next, status });
}
const transaction = await read(new URL("🧾️frame-build/🧮️frame-transaction/🦀️.rs", renderer));
assert.ok(/phase: AppFrameTransactionPhase::FrameDeferred,/u.test(transaction), "queued work runs before frame camera and chrome preparation");
assert.ok(/AppFrameTransactionPhase::FrameDeferred => \{[\s\S]*?complete_deferred_admission\(app\.interaction_available\(\)\)/u.test(transaction), "exact dispatch outcome controls entry into preparation");
assert.ok(/self\.phase = AppFrameTransactionPhase::BoardAuthority;\s*AppFrameTransactionStep::Pending/u.test(transaction), "the input phase proceeds to board authority after preparation");
console.log(`${order.length} deferred frame admission cases agree with SQLite`);
