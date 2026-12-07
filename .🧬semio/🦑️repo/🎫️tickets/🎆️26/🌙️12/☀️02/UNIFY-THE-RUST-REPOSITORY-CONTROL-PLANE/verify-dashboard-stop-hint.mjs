import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { emitKeypressEvents } from "node:readline";
import { PassThrough } from "node:stream";

const [vectorPath, keymapPath] = process.argv.slice(2);
const vector = JSON.parse(readFileSync(vectorPath, "utf8"));
const keymap = JSON.parse(readFileSync(keymapPath, "utf8"));
const [modifier, leader] = keymap.prefix.split("+");
assert.equal(modifier, "ctrl");
assert.equal(vector.variants[0].binding, keymap.bindings.find(({action}) => action === "stop-task").keys[0]);

const cancellable = new Set(["pending", "running"]);
const renderControl = (key) => key.ctrl ? `Ctrl+${key.name.toUpperCase()}` : key.sequence;
const projected = [];
for (const variant of vector.variants) {
  const input = new PassThrough();
  const keys = [];
  emitKeypressEvents(input);
  input.on("keypress", (_, key) => keys.push(key));
  input.end(Buffer.from([leader.charCodeAt(0) & 31, variant.binding.charCodeAt(0)]));
  assert.equal(keys.length, 2);
  for (const state of vector.states) {
    assert.equal(state.visible, cancellable.has(state.state));
    for (const {mode, keyPattern} of vector.modes) {
      const expected = keyPattern.replace("{binding}", variant.binding);
      const decoded = keys.slice(mode === "armed" ? 1 : 0).map(renderControl).join(" ");
      assert.equal(decoded, expected);
      projected.push({language: variant.language, state: state.state, mode, hint: state.visible ? [decoded, variant.label] : null});
    }
  }
}
assert.equal(projected.length, 24);
console.log(JSON.stringify(projected));
