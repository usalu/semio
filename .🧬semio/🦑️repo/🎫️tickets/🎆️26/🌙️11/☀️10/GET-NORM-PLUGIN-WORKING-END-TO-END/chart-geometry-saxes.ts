import { SaxesParser } from "saxes";
import { readFileSync } from "node:fs";
import { execFileSync } from "node:child_process";
import assert from "node:assert/strict";

const root = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures";
const fixture = JSON.parse(readFileSync(`${root}/scatter-chart.json`, "utf8"));
const lines = execFileSync(process.argv[2], { encoding: "utf8" }).trim().split("\n");
const parsed = lines.map((line) => {
  const elements: { name: string; attributes: Record<string, string> }[] = [];
  const parser = new SaxesParser();
  parser.on("opentag", (node) => elements.push({ name: node.name, attributes: node.attributes as Record<string, string> }));
  parser.write(line).close();
  return elements;
});
assert.deepEqual(parsed.map((nodes) => nodes.filter((node) => node.name === "path").length), [3, 1, 3, 1, 0]);
assert.equal(parsed[1][1].attributes.d.match(/ A60 60 /g)?.length, 2);
assert.equal(parsed[2].find((node) => node.name === "circle")?.attributes.r, "36.000");
assert.deepEqual(parsed[4].filter((node) => node.name === "circle").map(({ attributes }) => [Number(attributes.cx), Number(attributes.cy)]), fixture.positions);
console.log("Saxes chart geometry fixture passed");
