import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import { staticSiteIndex, staticSiteSelection } from "../🟦️.ts";
import { readBootDefaultExampleV1, resolveBootQueryExampleId } from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔗️boot-query/🟦️.ts";
import fixture from "./default-example.json" with { type: "json" };

test("the published selection seeds an example while an explicit query wins", () => {
  const html = '<html><head><title>Test</title><script type="module" crossorigin src="/entry.js"></script></head><body></body></html>';
  const document = new JSDOM(staticSiteIndex(html, staticSiteSelection(fixture.selection))).window.document;
  const fallback = readBootDefaultExampleV1(document);
  expect(fallback).toBe(fixture.default);
  for (const row of fixture.queries) expect(resolveBootQueryExampleId(row.search, fallback)).toBe(row.example);
});
