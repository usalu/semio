import assert from "node:assert/strict";
import { pathToFileURL } from "node:url";
import { resolve } from "node:path";
import { createRequire } from "node:module";
const { evaluate } = createRequire(resolve("package.json"))("mathjs");
const { torusCutIntervals } = await import(pathToFileURL(resolve("🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/✂️section/🍩️torus/intervals.ts")));
let seed = 814729;
const random = () => ((seed = (1664525 * seed + 1013904223) >>> 0) / 4294967296);
for (let n = 0; n < 3000; n++) {
  const major = 1 + 4 * random(), minor = 0.1 + 1.8 * random(), radial = 0.1 + random(), axial = 2 * random() - 1, depth = 8 * random() - 4;
  const arcs = torusCutIntervals(major, minor, radial, axial, depth);
  if (!arcs) continue;
  const f = v => {
    const a = radial * (major + minor * Math.cos(v)), b = depth - axial * minor * Math.sin(v);
    return [a + b, a - b];
  };
  for (let j = 0; j < 80; j++) {
    const v = 2 * Math.PI * (j + 0.37) / 80;
    const inside = arcs.some(a => [-2, -1, 0, 1, 2].some(k => v + 2 * Math.PI * k > a.lower && v + 2 * Math.PI * k < a.upper));
    const [x, y] = f(v);
    assert.equal(inside, x > 0 && y > 0, `coverage ${n} ${v}`);
  }
  for (const a of arcs) {
    for (let j = 0; j < 20; j++) {
      const x = a.lower + (a.upper - a.lower) * random(), y = x + (a.upper - x) * random();
      const [lo, hi, speed, bend] = a.product(x, y);
      assert.ok(lo >= -1e-12 && lo <= hi && speed >= 0 && bend >= 0);
      for (let k = 0; k <= 10; k++) {
        const v = x + (y - x) * k / 10;
        const [p, q] = f(v);
        const expected = p * q / (a.full ? 1 : (v - a.lower) * (a.upper - v));
        const actual = a.product(v, v)[0];
        assert.ok(Math.abs(actual - expected) < 1e-8 * Math.max(1, Math.abs(expected)), `value ${n}`);
        assert.ok(actual >= lo - 1e-10 && actual <= hi + 1e-10, `bounds ${n}`);
      }
      const h = Math.min(1e-4, (a.upper - a.lower) / 10000);
      const v = (x + y) / 2;
      if (v - h > a.lower && v + h < a.upper) {
        const prev = a.product(v-h,v-h)[0], cur = a.product(v,v)[0], next = a.product(v+h,v+h)[0];
        assert.ok(Math.abs((next-prev)/(2*h)) <= speed + 1e-6 * Math.max(1,speed), `speed ${n}`);
        assert.ok(Math.abs((next-2*cur+prev)/(h*h)) <= bend + 1e-5 * Math.max(1,bend), `bend ${n}`);
      }
    }
  }
}
assert.equal(torusCutIntervals(2, 1, 1, 0, 1), undefined);
for (const [major, minor, radial, axial, depth] of [[3, 1, 0.6, 0.8, 1.7], [2, 0.5, 1, 0.3, 0.1], [1, 1.5, 0.2, 0.9, 0.2]]) {
  for (const a of torusCutIntervals(major, minor, radial, axial, depth) ?? []) {
    for (let i = 1; i < 10; i++) {
      const v = a.lower + (a.upper - a.lower) * i / 10;
      const expected = evaluate("(A * (R + r * cos(v)))^2 - (D - C * r * sin(v))^2", { A: radial, R: major, r: minor, v, D: depth, C: axial }) / (a.full ? 1 : (v-a.lower)*(a.upper-v));
      assert.ok(Math.abs(a.product(v,v)[0] - expected) < 1e-10 * Math.max(1, Math.abs(expected)));
    }
  }
}
console.log("3000 deterministic interval and derivative cases and mathjs oracle passed");
