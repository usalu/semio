import assert from "node:assert/strict";
import { evaluateContourTarget } from "./live-contour-target.mjs";

const outline = x => JSON.stringify({ Contour: { start: [x, 120], segments: Array.from({ length: 15 }, (_, i) => i ? { Line: { to: [200, 200] } } : { Cubic: { control1: [x + 110, 40], to: [200, 200] } }) } });
const sample = x => ({ run: "framework.toolRun.7", status: "Running · Constructing", selected: "true", label: "Vegetable-tanned side", anchor: "1", x: String(x), y: "120", outline: outline(x) });
const valid = [sample(150), sample(151), sample(150)];
assert.equal(evaluateContourTarget(valid).outcome, "passed");
for (const [index, change] of [[1, { x: "150", outline: outline(150) }], [1, { run: "framework.toolRun.8" }], [1, { status: "Complete" }], [1, { status: "Paused" }], [2, { outline: outline(151) }], [1, { selected: "false" }], [1, { outline: null }], [1, { outline: outline(151).replace('200,200', '201,200') }]]) {
  const samples = valid.map(item => ({ ...item }));
  Object.assign(samples[index], change);
  assert.notEqual(evaluateContourTarget(samples).outcome, "passed");
}
console.log("Contour evaluator rejects stale, replaced, completed, unrestored, unselected and unavailable witnesses.");
