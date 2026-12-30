import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { JSDOM } from "jsdom";

const fixture = JSON.parse(await readFile(new URL("./pages-404-gate-dec30.json", import.meta.url), "utf8"));
for (const row of fixture.cases) {
  const dom = new JSDOM(`<html><head>${row.head}<link rel="icon" href="./icon.svg"></head></html>`, { url: "https://example.test/deep/document" });
  const { document, location } = dom.window;
  const bases = [...document.querySelectorAll("base")];
  const robots = [...document.querySelectorAll('meta[name="robots"]')];
  const valid = bases.length === 1 && bases[0].getAttribute("href") === "/" && robots.some(element => (element.getAttribute("content") ?? "").toLowerCase().split(/[\s,]+/u).includes("noindex"));
  assert.equal(valid, row.valid, row.id);
  assert.equal(location.pathname, "/deep/document", row.id);
  if (valid) assert.equal(document.querySelector('link[rel="icon"]').href, "https://example.test/icon.svg", row.id);
  dom.window.close();
}
console.log(`Checked ${fixture.cases.length} 404 cases with JSDOM`);
