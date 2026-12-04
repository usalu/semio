/** 🧪️ Ensures world and placement regressions cannot accept a failed model preview. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import Ajv from "ajv";

const load = name => JSON.parse(readFileSync(new URL(`./process-actions-${name}.json`, import.meta.url), "utf8"));
const world = load("world"), place = load("place");
const state = {k: 5, n: 5, vol: 0.172};
const failed = {...state, vol: null, preview: "Preview failed"};
const before = {k: 4, n: 4, vol: 0.174};
const published = new Ajv().compile({type: "object", required: ["k", "n", "vol"], properties: {k: {type: "integer"}, n: {type: "integer"}, vol: {type: "number", minimum: 0}}});
assert.ok(published(state));
assert.equal(published(failed), false);
const window = {__p0: {...before, s: before}, __f0: before, __n0: 4, __e0: {...state,k: 5}, __c0: state};
for (const [source, id] of [[world, "P6"], [world, "U-Cut-4"], [world, "U-Drill-4"], [world, "U-Attach-4"], [world, "F4"], [world, "E4"], [place, "PL5"]]) {
    const step = source.find(x => x.name.startsWith(id + " "));
    const callback = step.js.match(/h\.stepsNow\((s=>[^,]+),/)[1];
    const accepts = Function("window", `return (${callback})`)(window);
    assert.ok(accepts(state), id);
    assert.ok(accepts({...state, vol: id === "E4" ? state.vol : 0}), id);
    for (const vol of [null, NaN, Infinity, -0.5]) assert.equal(accepts({...state, vol}), false, id);
}
const cancel = world.find(x => x.name.startsWith("C5 "));
const evaluate = Function("window", `return (${cancel.js})`);
async function cancelWith(previous, current) {
    return evaluate({__c0: previous, __w: {settle: async () => {}, util: () => "select", prev: () => null}, __h: {wait: async () => {}, steps: () => current, ok: assert.ok, json: JSON.stringify}});
}
await cancelWith(state, state);
await assert.rejects(() => cancelWith(failed, failed), /document changed/);
await assert.rejects(() => cancelWith(state, {...state, vol: 0.173}), /document changed/);
console.log("World and placement reject failed previews and permit legitimate complete subtraction");
