/** 🧪️ Verifies the actual browser predicates for mounted examples and their rendered volume. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const steps = JSON.parse(readFileSync(new URL("./process-actions-docs.json", import.meta.url), "utf8"));
const root = new URL("../../../../../../../", import.meta.url);
const source = readFileSync(new URL("✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/🦀️.rs", root), "utf8");
const plate = source.split("pub const PROCESS_3D_PLATE_EXAMPLE_TEXT")[1].split('"#;')[0];
const [, width, depth, height] = plate.match(/box width=([\d.]+)m depth=([\d.]+)m height=([\d.]+)m/).map(Number);
const holes = [...plate.matchAll(/^drill radius=([\d.]+)m depth=([\d.]+)m pose=/gm)];
assert.equal(holes.length, 4);
assert.ok(holes.every(hole => +hole[2] >= height));
const volume = +(width * depth * height - holes.reduce((total, hole) => total + Math.PI * (+hole[1]) ** 2 * height, 0)).toFixed(4);
async function verify(name, state, body = "") {
    const step = steps.find(item => item.name.startsWith(name + " "));
    const document = {body: {innerText: body}};
    let now = 0;
    const Date = {now: () => (now += 51_000)};
    const h = {ok: assert.ok, json: JSON.stringify, wait: async () => {}};
    return Function("window", "document", "Date", `return (${step.js})`)({__h: h, __doc: async () => state}, document, Date);
}
const drilled = {picker: "Drilled Plate", rows: ["Plate", "Drill Corner 1", "Drill Corner 2", "Drill Corner 3", "Drill Corner 4"], steps: {k: 4, n: 4, vol: volume}};
const forest = {picker: "Concrete Forest", rows: ["Hexagonal Cut Concrete Forest Left"], steps: {k: 7, n: 7, vol: 70}};
const timber = {picker: "Demo", rows: ["Timber Beam"], steps: {k: 4, n: 4, vol: 0.174}};
for (const [step, state] of [["D5", drilled], ["D9", forest], ["D12", forest], ["D21", timber]]) {
    assert.deepEqual(JSON.parse(await verify(step, state)), state);
    await assert.rejects(() => verify(step, {...state, steps: {...state.steps, vol: null, preview: "Preview failed"}}), /timeout waiting/);
    await assert.rejects(() => verify(step, state, "Loading document"), /timeout waiting/);
}
await assert.rejects(() => verify("D5", {...drilled, steps: {...drilled.steps, vol: 0.03}}), /timeout waiting/);
await assert.rejects(() => verify("D21", {...timber, steps: {...timber.steps, vol: 1}}), /timeout waiting/);
console.log(`Examples reject pending and failed previews; Drilled Plate matches the analytic ${volume} m³ readout`);
