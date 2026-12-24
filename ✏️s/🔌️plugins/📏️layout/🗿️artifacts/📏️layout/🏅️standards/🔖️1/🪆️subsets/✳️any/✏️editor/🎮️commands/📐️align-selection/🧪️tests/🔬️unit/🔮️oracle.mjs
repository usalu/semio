/** 🔮️ Second implementation of the alignment and distribution geometry over three.js corner boxes; `--write` records its answers. */
import { readFileSync, writeFileSync } from "node:fs";
import { Box2, Vector2 } from "three";

const file = new URL("./🔣️.json", import.meta.url);
const fixture = JSON.parse(readFileSync(file, "utf8"));
const page = new Box2(new Vector2(0, 0), new Vector2(fixture.page.w, fixture.page.h));
const box = ([x, y, w, h, rotation]) => {
  const center = new Vector2(x + w / 2, y + h / 2);
  return new Box2().setFromPoints([[x, y], [x + w, y], [x + w, y + h], [x, y + h]].map(([px, py]) => new Vector2(px, py).rotateAround(center, rotation)));
};
const ALONG = { left: ["x", 0], center: ["x", 0.5], right: ["x", 1], top: ["y", 0], middle: ["y", 0.5], bottom: ["y", 1] };

function solve({ operation, frames }) {
  const rows = frames.map((frame) => ({ position: [frame.at[0], frame.at[1]], box: box(frame.at), free: !frame.locked && !frame.hidden, shown: !frame.hidden }));
  const shift = (row, axis, delta) => (row.position[axis === "x" ? 0 : 1] += delta);
  if (operation in ALONG) {
    const [axis, part] = ALONG[operation];
    const shown = rows.filter((row) => row.shown);
    const against = shown.length > 1 ? shown.reduce((union, row) => union.union(row.box), new Box2()) : page;
    const at = (target) => target.min[axis] + (target.max[axis] - target.min[axis]) * part;
    for (const row of rows) if (row.free) shift(row, axis, at(against) - at(row.box));
  } else {
    const axis = operation === "horizontal" ? "x" : "y";
    const free = rows.filter((row) => row.free).sort((a, b) => a.box.min[axis] + a.box.max[axis] - b.box.min[axis] - b.box.max[axis]);
    const size = (row) => row.box.max[axis] - row.box.min[axis];
    const gap = (free.at(-1).box.max[axis] - free[0].box.min[axis] - free.reduce((sum, row) => sum + size(row), 0)) / (free.length - 1);
    let cursor = free[0].box.min[axis];
    for (const row of free) {
      shift(row, axis, cursor - row.box.min[axis]);
      cursor += size(row) + gap;
    }
  }
  return rows.map((row) => row.position);
}

const write = process.argv.includes("--write");
let failed = 0;
for (const entry of fixture.cases) {
  const answer = solve(entry);
  if (write) entry.expected = answer.map((position) => position.map((value) => Number(value.toFixed(9))));
  else if (answer.some((position, i) => position.some((value, k) => Math.abs(value - entry.expected[i][k]) > 1e-6))) {
    failed += 1;
    console.error(`${entry.name}: ${JSON.stringify(answer)} != ${JSON.stringify(entry.expected)}`);
  }
}
if (write) writeFileSync(file, `${JSON.stringify(fixture, null, 2)}\n`);
console.log(`${fixture.cases.length - failed}/${fixture.cases.length} cases agree`);
process.exit(failed ? 1 : 0);
