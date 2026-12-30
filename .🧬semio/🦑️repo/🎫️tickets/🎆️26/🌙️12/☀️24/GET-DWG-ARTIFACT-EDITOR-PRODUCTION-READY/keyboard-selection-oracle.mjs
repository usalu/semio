import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { Database } from "bun:sqlite";
import { canvasKeyboardCursorStepV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🎯️keyboard-cursor/🟦️.tsx";
import { JsonLayersCanvasSession } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🗂️layers-session/🟦️.ts";

const path = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/✏️editor/🕹️interaction/🧪️tests/🧫️fixtures/keyboard-selection.json";
const fixture = JSON.parse(await readFile(path, "utf8"));
const db = new Database(":memory:");
db.run("CREATE TABLE lines (id TEXT, x REAL, low REAL, high REAL)");
const insert = db.query("INSERT INTO lines VALUES (?, ?, ?, ?)");
for (const line of fixture.lines) {
  assert.equal(line.start[0], line.end[0]);
  insert.run(line.id, line.start[0], Math.min(line.start[1], line.end[1]), Math.max(line.start[1], line.end[1]));
}
const hit = db.query("SELECT id FROM lines WHERE (x-?1)*(x-?1)+(max(low-?2,0,?2-high))*(max(low-?2,0,?2-high))<=?3*?3 ORDER BY (x-?1)*(x-?1)+(max(low-?2,0,?2-high))*(max(low-?2,0,?2-high)) LIMIT 1");
assert.equal(hit.get(...fixture.hit, fixture.tolerance)?.id, fixture.expectedSelection);
assert.equal(hit.get(...fixture.empty, fixture.tolerance), null);
const meta = { mode: "click", finish: "canvasCommitDraft", space: "app", escape: "app", drafting: false, cycles: false };
const view = { camera: fixture.camera, size: fixture.size };
let state = null, calls = [];
for (const key of fixture.keys) {
  const result = canvasKeyboardCursorStepV1(meta, state, { key, shift: false, alt: false, repeat: false }, view);
  assert.ok(result);
  state = result.cursor;
  calls.push(...result.calls);
}
assert.deepEqual([state.x, state.y], fixture.hit);
assert.deepEqual(calls.slice(-2).map(row => row[0]), ["down", "up"]);
assert.deepEqual(calls.slice(-2).map(row => row.slice(1, 3)), [[116, 100], [116, 100]]);
const escape = canvasKeyboardCursorStepV1(meta, state, { key: "Escape", shift: false, alt: false, repeat: false }, view);
assert.equal(escape, null);
const shifted = canvasKeyboardCursorStepV1(meta, state, { key: "Enter", shift: true, alt: false, repeat: false }, view);
assert.deepEqual(shifted.calls.map(row => [row[0], row[3]]), [["down", true], ["up", true]]);
const sent = [];
const layers = JSON.stringify([{ role: "meta", utility: "select", gesture: false, pick: { domainId: "fixture", granularity: "object" } }]);
const session = new JsonLayersCanvasSession(() => layers, fixture.camera, () => {}, (action, args) => { sent.push({ action, args }); });
session.setSize(...fixture.size, 1);
for (const [phase, x, y, extend] of shifted.calls) {
  if (phase === "down") session.pointerDown(x, y, 0, extend, { shift: extend });
  else if (phase === "up") session.pointerUp(x, y, { shift: extend });
}
for (let i = 0; i < 12; i++) await Promise.resolve();
assert.deepEqual(sent.map(row => row.action), ["canvasPointerDown", "canvasPointerUp"]);
assert.equal(sent[0].args.shift, true);
assert.equal(sent[1].args.shift, true);
console.log("SQLite hit and live pointer lane agree; Escape reaches the app and Shift is preserved.");
