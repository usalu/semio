/** 🧪 Verifies STEP and IDML oracle failures and public document observations. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { inspectIdml, inspectStep } from "./layout-transfer-oracles.mjs";

const fixture = JSON.parse(readFileSync(new URL("./layout-transfer-oracles.json", import.meta.url), "utf8"));
const zip = readFileSync(process.argv[2]);
const corrupt = readFileSync(process.argv[3]);
const step = source => inspectStep(Buffer.from(source), fixture.expected);
assert.equal(step(fixture.step).entities, 4);
assert.throws(() => step(fixture.step.replace("AUTOMOTIVE_DESIGN", "WRONG")), /STEP AP214 schema/);
assert.throws(() => step(fixture.step.replace("frame-1", "wrong-frame")), /selected frame geometry/);
assert.throws(() => step(fixture.step.replace("#4", "#3")), /instance IDs/);
assert.throws(() => step(fixture.step.replace("END-ISO-10303-21;", "")), /Part 21 envelope/);
assert.equal(inspectIdml(zip, fixture.expected).pageCount, 2);
assert.throws(() => inspectIdml(corrupt, fixture.expected), /missing Stories/);
assert.throws(() => inspectIdml(zip, { ...fixture.expected, story: "Different" }), /expected editable story/);
console.log("8 transfer oracle cases passed");
