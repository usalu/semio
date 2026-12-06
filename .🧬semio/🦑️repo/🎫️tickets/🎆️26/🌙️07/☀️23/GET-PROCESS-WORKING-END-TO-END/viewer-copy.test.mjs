/** 📋️ Checks that the browser scenario recognizes exactly the ordered Process clipboard fragment. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import Ajv from "ajv";

const steps = JSON.parse(readFileSync(new URL("./process-actions-viewer-copy.json", import.meta.url), "utf8"));
const read = input => input.find(step => step.name.startsWith("VC3"));
const captured = read(steps);
assert.ok(captured);
const expected = ["Crosscut To Length", "Cut Lap Joint", "Drill Dowel Hole", "Insert Dowel"];
const payload = expected.map((label, index) => ({ id: `step-${index}`, label, measure: {} }));
const validate = new Ajv().compile({ type: "array", minItems: 4, maxItems: 4, items: { type: "object", required: ["id", "label", "measure"], properties: { id: { type: "string", minLength: 1 }, label: { enum: expected }, measure: { type: "object" } } } });
assert.ok(validate(payload));
const check = (text, step = captured) => Function("window", `return (${step.js})`)({
    __viewerCopied: [text],
    __h: {
        until: async predicate => {
            const value = predicate();
            if (!value) throw new Error("clipboard not written");
            return value;
        },
        json: JSON.stringify,
        ok: assert.ok,
    },
});
assert.deepEqual(JSON.parse(await check(JSON.stringify(payload))).labels, expected);
await assert.rejects(() => check(undefined), /clipboard not written/);
await assert.rejects(() => check(JSON.stringify([...payload].reverse())), /ordered Process steps/);
await assert.rejects(() => check(JSON.stringify(payload.slice(0, 3))), /ordered Process steps/);
await assert.rejects(() => check(JSON.stringify(payload.map(item => ({ ...item, id: "same" })))), /distinct step IDs/);
const root = new URL("../../../../../../../", import.meta.url);
const processRoot = new URL("✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/", root);
const plateRust = readFileSync(new URL("🚪️io/📝️text/📸️snapshot/🦀️.rs", processRoot), "utf8");
const plate = plateRust.split("pub const PROCESS_3D_PLATE_EXAMPLE_TEXT")[1].split('"#;')[0];
const forest = readFileSync(new URL("🖼️assets/🌲️concrete-forest/🗣️.dsl.semio", processRoot), "utf8");
for (const [name, data, count] of [["Drilled Plate", plate, 4], ["Concrete Forest", forest, 7]]) {
    const example = [...data.matchAll(/id=([^\s]+) label="([^"]+)" enabled=/gu)].map(([, id, label]) => ({id, label, measure: {}}));
    assert.equal(example.length, count);
    const step = steps.find(item => item.name === `VC8 ${name} clipboard matches the ordered steps`);
    assert.ok(step, name);
    const encoded = JSON.stringify(example);
    const result = JSON.parse(await check(encoded, step));
    assert.deepEqual(result.ids, example.map(item => item.id));
    assert.equal(result.utf8Bytes, Buffer.byteLength(encoded));
    await assert.rejects(() => check(JSON.stringify(example.map((item, index) => index ? item : {...item, id: "wrong"})), step), /exact example IDs/);
}
for (const step of steps) assert.doesNotThrow(() => Function(`return (${step.js})`));
assert.equal(steps.filter(step => step.name.includes("remove original")).length, 4);
assert.ok(steps.find(step => step.name.includes("paste restores ordered steps and original preview")));
console.log("Viewer clipboard accepts the full ordered Process payload and rejects missing, reordered, partial or duplicate-ID data");
const opensActions = js => /h\.(actions|form|openActionsPane)\(/.test(js.slice(0, js.indexOf("stepsNow(")));
const unarmed = steps.filter(step => step.js.includes("stepsNow(") && !opensActions(step.js)).map(step => step.name);
assert.deepEqual(unarmed, [], "the Steps status line renders only in the Actions pane, so every step that reads it must open the pane first");
console.log("Every viewer scenario step that reads the Steps status line opens the Actions pane first");
