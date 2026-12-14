import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import assert from "node:assert/strict";

const root = dirname(fileURLToPath(import.meta.url));
const captures = ["🗑️generated/acceptance-1796803866284-2d4b3063/Family-House.ifc", "🗑️generated/house-content-preview/ifc-flight-without-body.ifc"];
for (const path of captures) {
  const text = readFileSync(join(root, path), "utf8");
  const rows = new Map([...text.matchAll(/^#(\d+)=(.*);$/gm)].map(([, id, row]) => [Number(id), row]));
  const target = [...rows].find(([, row]) => row.startsWith("IFCANNOTATION(") && row.includes("'South wall thickness'"));
  assert.ok(target);
  const definition = Number(target[1].match(/,#(\d+)\)$/)[1]);
  const shape = Number(rows.get(definition).match(/\(#(\d+)\)/)[1]);
  const refs = [...rows.get(shape).matchAll(/#(\d+)/g)].map((m) => Number(m[1])).slice(1);
  const point = (id) => rows.get(id).match(/IFCCARTESIANPOINT\(\(([^,]+),([^,)]+)\)\)/).slice(1).map(Number);
  const curve = (id) => [...rows.get(id).matchAll(/#(\d+)/g)].map((m) => point(Number(m[1])));
  assert.equal(refs.length, 6);
  const firstArrow = curve(refs[3]);
  const secondArrow = curve(refs[4]);
  const [from, to] = [firstArrow[1], secondArrow[1]];
  const dx = to[0] - from[0], dy = to[1] - from[1], length = Math.hypot(dx, dy);
  assert.ok(length > 1e-9);
  const arrow = (tip, direction) => {
    const wing = 0.15 * 0.17, side = [-direction[1], direction[0]];
    const base = [tip[0] + direction[0] * 0.15, tip[1] + direction[1] * 0.15];
    return [[base[0] + side[0] * wing, base[1] + side[1] * wing], tip, [base[0] - side[0] * wing, base[1] - side[1] * wing]];
  };
  const direction = [dx / length, dy / length];
  const expected = [arrow(from, direction), arrow(to, direction.map((v) => -v))];
  const matches = (a, b) => a.every((p, i) => p.every((v, j) => Math.abs(v - b[i][j]) < 1e-9));
  assert.ok(matches(firstArrow, expected[0]) && matches(secondArrow, expected[1]));
  const changed = structuredClone(firstArrow); changed[0][0] += 0.01;
  assert.ok(!matches(changed, expected[0]));
  console.log(path, "two arrow polylines match warm wing geometry; mutation rejected");
}
