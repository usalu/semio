import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { manyFailures, largeFailures } from "./regression-gate.mjs";

const { many, large } = JSON.parse(await readFile(new URL("./regression-gate-vectors.json", import.meta.url)));
const clone = value => structuredClone(value);
assert.deepEqual(manyFailures(many), []); assert.deepEqual(largeFailures(large), []);
for (const mutate of [r => r.stopped = "interrupted", r => r.events.pop(), r => r.events = null, r => r.live.added--, r => r.live.walls--, r => r.drawn[4] = null, r => r.drawn[3] = 10, r => r.world = [[900, "1"]], r => r.world = [null], r => r.reload.walls--, r => r.reload.counted--, r => r.reload.axes[0][1].line = 77, r => delete r.reload]) { const changed = clone(many); mutate(changed); assert.notEqual(manyFailures(changed).length, 0); }
for (const mutate of [r => r.stopped = "interrupted", r => delete r.wallsAt, r => delete r.world3dAt, r => r.moreWall.walls--, r => r.typed[1].shown = "0.1", r => r.typed.pop(), r => r.typed[0] = null, r => r.stored.walls--, r => r.stored.added[0] = 0.1, r => r.stored.added.push(0.35), r => r.reload.counted--, r => r.reload.added[0] = 0.2, r => delete r.reload]) { const changed = clone(large); mutate(changed); assert.notEqual(largeFailures(changed).length, 0); }
console.log("PASS: synthetic many-edit and large-model gate outcomes, including stopped and independent failure cases");
