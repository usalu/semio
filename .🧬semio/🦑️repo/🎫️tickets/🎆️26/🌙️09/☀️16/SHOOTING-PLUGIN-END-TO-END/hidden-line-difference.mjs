// 🕳️ Lists the hidden-line pieces one renderer draws and the other does not, and what else lies under them.
// usage: node hidden-line-difference.mjs <ticket> <case>
import { readFileSync } from "node:fs";
import { join } from "node:path";

const [ticket, name] = process.argv.slice(2);
const segments = (markup, kind) => [...markup.matchAll(new RegExp(`<g id="${kind}-lines"[^>]*>(.*?)(?=<g id="[a-z]+-lines"|</svg>)`, "gs"))].flatMap(([, body]) => [...body.matchAll(/ d="([^"]*)"/g)].flatMap(([, data]) => data.split("M").slice(1).flatMap((subpath) => {
  const points = [...subpath.matchAll(/(-?[\d.]+),(-?[\d.]+)/g)].map((point) => [Number(point[1]), Number(point[2])]);
  if (subpath.includes("Z")) points.push(points[0]);
  return points.slice(1).map((to, at) => [points[at], to]);
})));
const distance = ([x, y], [[ax, ay], [bx, by]]) => {
  const dx = bx - ax, dy = by - ay;
  const t = Math.max(0, Math.min(1, ((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy || 1)));
  return Math.hypot(x - ax - t * dx, y - ay - t * dy);
};
const near = (point, list) => list.some((segment) => distance(point, segment) < 0.3);
const [rust, react] = ["real-models-rust", "real-models"].map((folder) => readFileSync(join(ticket, "🗑️generated", folder, `${name}.svg`), "utf8"));
for (const [label, ours, theirs] of [["rust only", rust, react], ["react only", react, rust]]) {
  const hidden = segments(theirs, "hidden");
  const solid = [...segments(ours, "visible"), ...segments(ours, "outline")];
  const pieces = [];
  let total = 0, underSolid = 0;
  for (const segment of segments(ours, "hidden")) {
    const [from, to] = segment;
    const length = Math.hypot(to[0] - from[0], to[1] - from[1]);
    const steps = Math.max(1, Math.ceil(length / 0.5));
    let run = 0, under = 0;
    for (let step = 0; step < steps; step++) {
      const point = [0, 1].map((axis) => from[axis] + ((step + 0.5) / steps) * (to[axis] - from[axis]));
      if (near(point, hidden)) continue;
      run += length / steps;
      if (near(point, solid)) under += length / steps;
    }
    total += run;
    underSolid += under;
    if (run > 4) pieces.push({ run: Math.round(run), under: Math.round(under), from, to });
  }
  console.log(`${label}: ${total.toFixed(0)} px, of which ${underSolid.toFixed(0)} px lie under a solid line of the same drawing; ${pieces.length} long pieces`);
  for (const piece of pieces.sort((a, b) => b.run - a.run).slice(0, 8)) console.log(JSON.stringify(piece));
}
