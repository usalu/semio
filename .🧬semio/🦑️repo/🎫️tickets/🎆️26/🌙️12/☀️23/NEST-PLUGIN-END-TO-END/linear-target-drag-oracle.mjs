import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { resolve } from "node:path";

const { Vector2 } = createRequire(resolve("package.json"))("three");
const fixture = "✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧫️fixtures/linear-target-drag.json";
const test = JSON.parse(readFileSync(fixture, "utf8"));
const curve = test.curve.map(coords => new Vector2(...coords));
const edit = delta => curve.map((point, index) => index === test.vertex ? point.clone().add(new Vector2(...delta)) : point);
const runLengths = points => points.slice(1).map((point, index) => point.distanceTo(points[index]));
const fit = points => {
    const runs = runLengths(points);
    let cursor = 0;
    let placed = 0;
    for (const length of test.elements) {
        const run = runs.findIndex((remaining, index) => index >= cursor && remaining >= length);
        if (run < 0) continue;
        runs[run] -= length;
        cursor = run;
        placed++;
    }
    return placed;
};
const moved = edit(test.move);
assert.deepEqual(moved.map(point => point.toArray()), test.expectedCurve);
assert.equal(fit(curve), test.initialPlaced);
assert.equal(fit(moved), test.finalPlaced);
assert.equal(Math.min(...runLengths(edit(test.collapse))), 0);
console.log("Three.js confirmed vertex movement, collapsed run, and linear fit counts.");
