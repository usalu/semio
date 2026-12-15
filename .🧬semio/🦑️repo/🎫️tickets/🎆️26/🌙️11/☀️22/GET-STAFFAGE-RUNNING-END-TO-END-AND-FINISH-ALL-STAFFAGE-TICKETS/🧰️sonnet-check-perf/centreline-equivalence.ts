import { centreLineOf as before } from "./centreline-old.ts";
import { centreLineOf as after } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🧵️centreline/🟦️.ts";
function torus(R: number, r: number, n: number, m: number, wobble: number) {
  const p: number[] = [], idx: number[] = [];
  for (let i = 0; i < n; i++) for (let j = 0; j < m; j++) {
    const u = (i / n) * 2 * Math.PI, v = (j / m) * 2 * Math.PI, rr = r * (1 + wobble * Math.sin(3 * u));
    p.push((R + rr * Math.cos(v)) * Math.cos(u), (R + rr * Math.cos(v)) * Math.sin(u), rr * Math.sin(v));
  }
  for (let i = 0; i < n; i++) for (let j = 0; j < m; j++) {
    const a = i * m + j, b = ((i + 1) % n) * m + j, c = ((i + 1) % n) * m + ((j + 1) % m), d = i * m + ((j + 1) % m);
    idx.push(a, b, c, a, c, d);
  }
  return { p: new Float64Array(p), idx: new Uint32Array(idx) };
}
let same = 0, diff = 0;
for (const [R, r, n, m, w] of [[1, 0.2, 24, 10, 0], [2, 0.1, 40, 8, 0.2], [0.5, 0.15, 16, 12, 0.1]] as const) {
  const t = torus(R, r, n, m, w);
  const a = JSON.stringify(before({}, t.p, t.idx)), b = JSON.stringify(after({}, t.p, t.idx));
  a === b ? same++ : diff++;
  console.log(`torus ${R} ${r}: ${a === b ? "identical" : "DIFFERENT"} (${a.length} chars, ${a === "undefined" ? "undefined" : "centre line"})`);
}
console.log({ same, diff });
