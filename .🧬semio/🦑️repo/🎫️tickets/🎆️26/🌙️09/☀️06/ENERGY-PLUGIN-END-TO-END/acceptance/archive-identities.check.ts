/** 🧪️ Keeps same-ID archive namespaces distinct and rejects ambiguous links. */
import {strict as assert} from "node:assert";
import {JSDOM} from "jsdom";
import fixture from "./archive-identities.fixture.json";
import {selectArchiveLink} from "./archive-identities.ts";
const dom = new JSDOM(`<a href="${fixture.legacy}">old</a><a href="${fixture.browser}">new</a>`, {url: fixture.origin});
const paths = [...dom.window.document.querySelectorAll("a")].map(a => a.getAttribute("href")!);
assert.equal(selectArchiveLink(paths, fixture.origin, fixture.id, fixture.uri), fixture.legacy);
assert.equal(selectArchiveLink(paths, fixture.origin, fixture.id, null), fixture.browser);
assert.equal(selectArchiveLink([...paths, fixture.legacy], fixture.origin, fixture.id, fixture.uri), null);
assert.equal(selectArchiveLink(paths, fixture.origin, "missing", null), null);
console.log("archive namespace fixture passed");
