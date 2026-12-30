import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { JSDOM } from "jsdom";

const source = await readFile("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🟦️.tsx", "utf8");
const root = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧪️tests/🧫️fixtures/";
const cases = JSON.parse(await readFile(root + "remove-focus.json", "utf8"));
const start = source.indexOf('    const wanted = focus.current;'), end = source.indexOf("\n  });", start);
assert(start >= 0 && end > start);
const layout = new Function("focus", "busy", "purgeFocusOrigin", "removeFocusOrigin", "renameFocusOrigin", "document", "target", "HTMLInputElement", source.slice(start, end));
for (const row of cases) {
  const dom = new JSDOM('<button id="origin">Remove</button><button id="undo">Undo</button><button id="outside">Outside</button>');
  const {document,HTMLInputElement} = dom.window, origin = document.querySelector("#origin"), undo = document.querySelector("#undo"), outside = document.querySelector("#outside");
  origin.focus();
  if (row.moved) outside.focus(); else origin.remove();
  const focus = {current:"undo"}, purge = {current:null}, remove = {current:origin}, rename = {current:null};
  layout(focus, false, purge, remove, rename, document, key => key === "undo" ? undo : undefined, HTMLInputElement);
  assert.equal(document.activeElement, row.moved ? outside : undo, row.focus);
  assert.equal(focus.current, null);
  dom.window.close();
}
const toggleStart = source.indexOf('() => { if (trash) { setPurging(null);');
const toggleEnd = source.indexOf(' }, { "aria-expanded": trash', toggleStart);
assert(toggleStart >= 0 && toggleEnd > toggleStart);
const toggleText = source.slice(toggleStart, toggleEnd) + " }";
const makeToggle = new Function("trash", "setPurging", "setTrash", "focus", "return (" + toggleText + ")");
for (const key of ["keep", "purge:document", "open:other"]) {
  let purging = "document", expanded = true; const focus = {current:key};
  makeToggle(true, value => {purging = value;}, value => {expanded = value;}, focus)();
  assert.equal(purging, null); assert.equal(expanded, false);
  assert.equal(focus.current, key === "open:other" ? key : null);
}
let purging = null, expanded = false; const focus = {current:"open:other"};
makeToggle(false, value => {purging = value;}, value => {expanded = value;}, focus)();
assert.equal(purging, null); assert.equal(expanded, true); assert.equal(focus.current, "open:other");
console.log("Source callbacks preserved focus and cleared hidden confirmations in JSDOM");
