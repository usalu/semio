import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import fixture from "./document-census-fixture.json" with { type: "json" };

test("the independent SVG DOM yields the neutral census", () => {
  const document = new JSDOM(fixture.svg, { contentType: "image/svg+xml" }).window.document;
  const root = document.documentElement;
  const layers = [...root.querySelectorAll("g,path")];
  const segments = layers.filter(node => node.localName === "path").reduce((n, node) => n + (node.getAttribute("d")?.match(/[ML]/g)?.length ?? 0), 0);
  expect([root.children.length, layers.length, 0, segments]).toEqual(fixture.expected);
});
