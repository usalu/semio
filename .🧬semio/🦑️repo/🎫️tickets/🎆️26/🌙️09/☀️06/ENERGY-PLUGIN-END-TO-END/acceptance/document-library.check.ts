/** 🧪️ Independently checks the release locators against the neutral browser-library fixture. */
import {strict as assert} from "node:assert";
import {JSDOM} from "jsdom";
import fixture from "./document-library.fixture.json";
import {LIBRARY, DOCUMENT_ROW, OPEN_DOCUMENT, CURRENT_DOCUMENT} from "./document-library.ts";
const document = new JSDOM(fixture.markup).window.document;
const library = document.querySelector(LIBRARY)!;
assert.deepEqual([...library.querySelectorAll(DOCUMENT_ROW)].map(row => row.getAttribute("data-semio-document-id")), fixture.ids);
assert.equal(library.querySelector(CURRENT_DOCUMENT)?.getAttribute("data-semio-document-id"), fixture.current);
assert.equal(library.querySelectorAll(OPEN_DOCUMENT).length, 2);
assert.ok(library.querySelector('[data-semio-focus="close"]'));
assert.equal(library.querySelectorAll('[data-semio-documents], [data-document-open]').length, 0);
console.log("browser document-library fixture passed");
