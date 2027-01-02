import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import { Matrix3, Vector2 } from "three";
import { Database } from "bun:sqlite";

const fixture = process.argv[2];
const { transformedExtent: law } = JSON.parse(readFileSync(fixture, "utf8"));
const matrix = ([a, b, c, d, x, y]) => new Matrix3().set(a, c, x, b, d, y, 0, 0, 1);
const place = matrix(law.outer).multiply(matrix(law.inner));
const [x, y, width, height] = law.path;
const corners = [[x, y], [x + width, y], [x + width, y + height], [x, y + height]].map(
  ([x, y]) => new Vector2(x, y).applyMatrix3(place),
);
assert.deepEqual([Math.max(...corners.map((point) => point.x)), Math.max(...corners.map((point) => point.y))], law.expected);

const db = new Database(":memory:");
db.exec("create table roots (slot integer primary key, x real, y real)");
const set = db.query("insert or replace into roots values (?, ?, ?)");
const maximum = db.query("select max(x) as x, max(y) as y from roots");
for (let index = 0; index < law.rootCount; index++) set.run(index, 0, 0);
for (const row of law.initial) set.run(...row);
for (const { slot, corner, maximum: expected } of law.updates) {
  set.run(slot, ...corner);
  const { x, y } = maximum.get();
  assert.deepEqual([x, y], expected);
}
db.close();
console.log("Three.js and SQLite verified transformed corners and shrinking maxima");
