import { readFileSync } from "node:fs";
import { JSDOM } from "jsdom";
import assert from "node:assert/strict";

const cases = JSON.parse(readFileSync(new URL("./xlsx-array-one-unit-cases.json", import.meta.url), "utf8"));
const { DOMParser } = new JSDOM("").window;
const rectangle = value => {
    const cell = token => {
        const match = /^([A-Z]+)([1-9][0-9]*)$/.exec(token);
        assert.ok(match);
        return [+match[2], [...match[1]].reduce((n, c) => n * 26 + c.charCodeAt(0) - 64, 0) - 1];
    };
    const [a, b = a] = value.split(":").map(cell);
    return [...a, ...b];
};
const intersects = (a, b) => a[0] <= b[2] && b[0] <= a[2] && a[1] <= b[3] && b[1] <= a[3];
for (const test of cases) {
    const doc = new DOMParser().parseFromString(test.xml, "application/xml");
    assert.equal(doc.querySelectorAll("parsererror").length, 0);
    const target = test.target;
    let result = "ok";
    if ([...doc.getElementsByTagNameNS("*", "mergeCell")].some(n => intersects(target, rectangle(n.getAttribute("ref"))))) result = "array rectangle overlaps merged cells";
    else {
        const formulas = [...doc.getElementsByTagNameNS("*", "f")].filter(n => n.getAttribute("t") === "array");
        const malformed = formulas.some(f => {
            const range = rectangle(f.getAttribute("ref"));
            const anchor = rectangle(f.parentNode.getAttribute("r"));
            return range[0] !== anchor[0] || range[1] !== anchor[1];
        });
        if (malformed) result = "invalid array formula anchor or range";
        else if (formulas.some(f => intersects(target, rectangle(f.getAttribute("ref"))))) result = "array rectangle overlaps an existing array formula";
        else if ([...doc.getElementsByTagNameNS("*", "c")].some(c => intersects(target, rectangle(c.getAttribute("r"))))) result = "array rectangle contains an occupied cell";
    }
    assert.equal(result, test.expected, test.id);
}
console.log("jsdom independent XML fixture outcomes passed");
