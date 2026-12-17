import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createCanvas } from "@napi-rs/canvas";

const [fixturePath, vectorFixturesPath] = process.argv.slice(2);
const [fixture, vectorFixtures] = await Promise.all(
  [fixturePath, vectorFixturesPath].map(async path => JSON.parse(await readFile(path, "utf8"))),
);
const source = vectorFixtures.find(row => row.name === fixture.source);
assert(source, "The source fixture exists");
const { transform, content } = source.expected.nodes[0];
const canvas = createCanvas(32, 32);
const paint = canvas.getContext("2d");
paint.setTransform(...transform);
const matrix = paint.getTransform();
const quad = [[0, 0], [content.width, 0], [content.width, content.height], [0, content.height]]
  .map(([x, y]) => matrix.transformPoint({ x, y }))
  .map(({ x, y }) => [x, y]);
paint.beginPath();
paint.rect(0, 0, content.width, content.height);
const hits = fixture.points.map(([x, y]) => paint.isPointInPath(x, y));
assert.deepEqual(quad, fixture.quad);
assert.deepEqual(hits, fixture.hits);
console.log(JSON.stringify({ quad, hits }));
