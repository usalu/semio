import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";
import { minBy, range, sum } from "lodash";

const fixture = JSON.parse(await readFile(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🖋️ink-canvas-surface/📎️connector-keys.json", import.meta.url), "utf8"));
const point = {
  type: "object",
  required: ["x", "y"],
  properties: { x: { type: "number" }, y: { type: "number" } },
};
const schema = {
  type: "object",
  required: ["from", "to", "open", "move", "repeats", "cancel", "moved", "attach"],
  properties: {
    from: point, to: point, moved: point,
    open: { const: "F2" }, move: { const: "ArrowRight" }, cancel: { const: "Escape" },
    repeats: { type: "integer", minimum: 1 },
    attach: { type: "object", required: ["key", "block", "expected"], properties: { key: { const: " " }, block: point } },
  },
};
assert(new Ajv().validate(schema, fixture));
assert.deepEqual({ ...fixture.from, x: fixture.from.x + sum(range(fixture.repeats + 1).map(() => 1)) }, fixture.moved);

const { x, y, width, height, id } = fixture.attach.block;
const sides = [
  ["n", x + width / 2, y], ["e", x + width, y + height / 2],
  ["s", x + width / 2, y + height], ["w", x, y + height / 2],
];
const distance = ([, px, py]) => Math.hypot(px - fixture.from.x, py - fixture.from.y);
const nearest = minBy(sides, distance);
assert(distance(nearest) <= 14);
assert.deepEqual({ blockId: id, anchor: nearest[0] }, fixture.attach.expected);
console.log("Keyboard connector fixture agrees with the independent movement and attachment oracle.");
