/** 🧪️ Evaluates the viewer retirement diagnostic against independent performance witnesses. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const steps = JSON.parse(readFileSync(new URL("./process-actions-viewer-close-diagnostic.json", import.meta.url), "utf8"));
const returns = steps.filter(x => x.name.includes("retires the Viewer"));
assert.deepEqual(returns.map(x => x.name.split(":")[0]), ["plain", "canvas", "keys", "canvas-and-keys"]);
const mark = (instanceId, startTime, pluginId = "process") => ({startTime, detail: {pluginId, instanceId}});
async function sample(started, finished) {
    const evaluate = Function("window", "document", "performance", `return (${returns[0].js})`);
    const document = { querySelector: () => ({}), querySelectorAll: () => [{}] };
    const h = {
        panel: async () => {},
        find: () => ({click() {}}),
        until: async (predicate, _, message) => {
            const value = predicate();
            if (!value) throw new Error(message);
            return value;
        },
        json: JSON.stringify,
    };
    const performance = {
        now: () => 10,
        getEntriesByName: name => name.endsWith("retiring") ? started : finished,
    };
    return JSON.parse(await evaluate({__h: h}, document, performance));
}
assert.deepEqual(await sample([mark(3, 11)], [mark(3, 15)]), {instanceId: 3, elapsedMs: 4});
await assert.rejects(() => sample([mark(3, 9)], [mark(3, 15)]), /retirement start/);
await assert.rejects(() => sample([mark(3, 11)], [mark(3, 5), mark(2, 15)]), /same instance/);
await assert.rejects(() => sample([mark(3, 11)], [mark(3, 15, "other")]), /same instance/);
console.log("Viewer diagnostic requires a fresh retirement start and matching same-instance completion");
