import assert from "node:assert/strict";
import { JSDOM } from "jsdom";
import { readFile } from "node:fs/promises";
import { resolve, join } from "node:path";
import { parseSiteDrawingV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🖼️drawing/🟦️.ts";
import cases from "./site-drawing-policy-cases.json" with { type: "json" };
for (const row of cases) {
  const doc = new JSDOM(row.source, { contentType: "image/svg+xml" }).window.document;
  const tags = new Set(["svg", "g", "path", "rect", "circle", "ellipse", "line", "polyline", "polygon"]);
  const attrs = new Set(["xmlns", "viewBox", "width", "height", "role", "aria-labelledby", "d", "x", "y", "x1", "y1", "x2", "y2", "cx", "cy", "r", "rx", "ry", "points", "transform", "fill", "stroke", "stroke-width", "stroke-linecap", "stroke-linejoin", "stroke-dasharray", "fill-rule", "clip-rule", "opacity"]);
  const paints = new Set(["none", "currentColor", "var(--base)", "var(--muted-foreground)"]);
  const oracle = [...doc.querySelectorAll("*")].every(node => tags.has(node.localName) && [...node.attributes].every(attr => attrs.has(attr.name) && (!(attr.name === "fill" || attr.name === "stroke") || paints.has(attr.value))));
  assert.equal(oracle, row.valid, row.id);
  let accepted = true;
  try { parseSiteDrawingV1(row.source, row.id); } catch { accepted = false; }
  assert.equal(accepted, row.valid, row.id);
}
const siteRoot = resolve(import.meta.dir, "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🀄️wfc/🌐️site");
const site = JSON.parse(await readFile(join(siteRoot, "🔣️.json"), "utf8"));
for (const name of new Set([site.icon, ...site.editors.map((editor: { picture: string }) => editor.picture)]) as Set<string>) {
  const source = await readFile(join(siteRoot, name), "utf8");
  assert.equal(new JSDOM(source, { contentType: "image/svg+xml" }).window.document.documentElement.localName, "svg", name);
  assert.ok(parseSiteDrawingV1(source, name).viewBox, name);
}
console.log(JSON.stringify({ cases: cases.length, wfcDrawings: 6, oracle: "jsdom", result: "passed" }));
