import { readFileSync } from "node:fs";
import { strict as assert } from "node:assert";
import { createRequire } from "node:module";
const { Vector2, ShapeUtils } = createRequire(import.meta.url)("three");
const input = JSON.parse(readFileSync(new URL("./🧪️step-sector-neutral.json", import.meta.url)));
for (const test of input.cases) {
 const midpoint = [input.radius * Math.cos(test.sweep / 2), input.radius * Math.sin(test.sweep / 2), 0];
 midpoint.forEach((value, i) => assert.ok(Math.abs(value - test.midpoint[i]) < 1e-12));
 const endpoint = [input.radius * Math.cos(test.sweep), input.radius * Math.sin(test.sweep)];
 assert.ok(Math.abs(endpoint[0]) < 1e-12 && Math.abs(endpoint[1] - input.radius) < 1e-12);
 const polygon = [new Vector2(0, 0), ...Array.from({ length: 65537 }, (_, i) => new Vector2(input.radius * Math.cos(test.sweep * i / 65536), input.radius * Math.sin(test.sweep * i / 65536)))];
 assert.ok(Math.abs(Math.abs(ShapeUtils.area(polygon)) * input.height - test.volume) < 1e-7);
 const occurrences = new Map();
 for (const loop of test.loops) {
  const directed = loop.map(token => { const sign = token.at(-1), key = token.slice(0, -1), pair = input.edges[key]; assert.ok(pair); const dirs = occurrences.get(key) ?? []; dirs.push(sign); occurrences.set(key, dirs); return sign === '+' ? pair : [...pair].reverse(); });
  directed.forEach((edge, i) => assert.equal(edge[1], directed[(i + 1) % directed.length][0]));
 }
 for (const [edge, directions] of occurrences) assert.deepEqual(directions.sort(), ['+', '-'], edge);
 assert.equal(occurrences.size, Object.keys(input.edges).length);
}
console.log('Three.js confirms sector endpoints, midpoints, polygon volumes and closed opposite coedges');
