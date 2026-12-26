/** ⚖️ The mapping against a measured page: a band of 22 px under each drawing moved the roof's corner from (207,181) to (215,173). usage: node drawn-points-law.mjs */
import assert from "node:assert/strict";
import { mapped, REFERENCE } from "./drawn-points.mjs";

/* the drawings as the unchanged page was measured: a point must stay exactly where it was */
const unchanged = [[0, 29], [700, 29], [0, 437], [700, 437]].map(([x, y]) => ({ x, y, width: 700, height: 408 }));
for (const [x, y] of [[680, 250], [95, 320], [20, 250], [1100, 600]]) assert.deepEqual(mapped(unchanged, x, y), [x, y]);
const round = ([x, y]) => [Math.round(x), Math.round(y)];
assert.deepEqual(round(mapped(REFERENCE, 95, 320)), [95, 320]);
assert.deepEqual(round(mapped(REFERENCE.map(r => ({ ...r, height: 386 })), 207, 181)), [215, 173]);
assert.deepEqual(mapped(REFERENCE.map(r => ({ ...r, height: 386 })), 500, 12), [500, 12]);
assert.deepEqual(mapped([], 95, 320), [95, 320]);
console.log("drawn points law holds");
