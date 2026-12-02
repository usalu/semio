import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { JSDOM } from "jsdom";

const { window } = new JSDOM("");
const serializer = new window.XMLSerializer();
const fixtures = JSON.parse(readFileSync(new URL("./xlsx-restore-reverse-identity-cases.json", import.meta.url)));
for (const fixture of fixtures.cases) {
    const { children, attrs = [], removed = [], added = [], modified = [], order } = fixture;
    if (new Set(removed).size !== removed.length || modified.some(([, text]) => text === null)) {
        assert.equal(fixture.expected, null, fixture.name);
        continue;
    }
    const document = window.document.implementation.createDocument(null, "row");
    const root = document.documentElement;
    for (const [name, value] of attrs) root.setAttribute(name, value);
    const cell = value => { const node = document.createElement("v"); node.textContent = value; return node; };
    for (const text of children) root.appendChild(cell(text));
    const actual = root.cloneNode(true);
    for (const [index, text] of modified) actual.childNodes[index].textContent = text;
    for (const index of [...removed].sort((a, b) => b - a)) actual.childNodes[index].remove();
    for (const [index, value] of [...added].sort((a, b) => a[0] - b[0])) {
        actual.insertBefore(cell(value), actual.childNodes[index] ?? null);
    }
    if (order) {
        const values = new Map(Array.from(actual.attributes, item => [item.name, item.value]));
        for (const item of Array.from(actual.attributes)) actual.removeAttribute(item.name);
        for (const name of order) actual.setAttribute(name, values.get(name));
    }
    assert.equal(serializer.serializeToString(actual) === serializer.serializeToString(root), fixture.expected, fixture.name);
}
for (const fixture of fixtures.composed) {
    const document = window.document.implementation.createDocument(null, "root");
    const root = document.documentElement;
    const element = ({ name, attrs = [], value }) => {
        const node = document.createElement(name);
        for (const [name, value] of attrs) node.setAttribute(name, value);
        node.textContent = value;
        return node;
    };
    for (const value of fixture.base) root.appendChild(element(value));
    const actual = root.cloneNode(true);
    function apply({ removed = [], added = [], modified = [] }) {
        if (modified.some(([index]) => index >= actual.childNodes.length)) return false;
        for (const [index, edit] of modified) {
            const node = actual.childNodes[index];
            if (edit.replacement) {
                node.replaceWith(element(edit.replacement));
            } else {
                const { removed = [], added = [], order } = edit.attributes;
                const values = new Map(Array.from(node.attributes, item => [item.name, item.value]));
                for (const item of Array.from(node.attributes)) node.removeAttribute(item.name);
                for (const name of removed) values.delete(name);
                for (const [name, value] of added) values.set(name, value);
                for (const name of order) node.setAttribute(name, values.get(name));
            }
        }
        for (const index of [...removed].sort((a, b) => b - a)) actual.childNodes[index].remove();
        for (const [index, value] of [...added].sort((a, b) => a[0] - b[0])) actual.insertBefore(element(value), actual.childNodes[index] ?? null);
        return true;
    }
    assert.ok(apply(fixture.forward), fixture.name);
    const result = apply(fixture.reverse) ? serializer.serializeToString(actual) === serializer.serializeToString(root) : null;
    assert.equal(result, fixture.expected, fixture.name);
}
console.log("Passed " + (fixtures.cases.length + fixtures.composed.length) + " reverse identity cases with jsdom");
