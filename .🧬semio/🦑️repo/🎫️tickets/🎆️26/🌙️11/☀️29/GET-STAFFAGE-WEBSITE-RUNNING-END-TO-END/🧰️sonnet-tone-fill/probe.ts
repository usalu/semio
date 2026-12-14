/** [DEBUG] Probes screenIn against dotsIn on the small shape and times the lawn. Usage: bun probe.ts */
import { readFileSync } from "node:fs";
const R = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage";
const { screenIn, dotsIn } = await import(`${R}/🔨️modules/🎨️depiction/🎭️style/🟦️.ts`);
const V = JSON.parse(readFileSync(`${R}/🧫️fixtures/🎭️style-paint/🔣️.json`, "utf8")).site;
const rings = (s: { outer: number[][]; holes: number[][][] }) => [s.outer, ...s.holes].map((r) => r.map(([x, y]) => ({ x: x!, y: y! })));
const w = 0.11;
const small = rings(V.small);
const ref = dotsIn(small, 0.3, 45, () => w);
const { region, edge } = screenIn(small, 0.3, 45, w);
console.log("small ref", ref.length, "edge", edge.length, "region commands", region.length);
const t = performance.now();
const lawn = screenIn(rings(V.lawn), 0.3, 45, w);
console.log("lawn edge", lawn.edge.length, "region commands", lawn.region.length, "ms", Math.round(performance.now() - t), "rss MB", Math.round(process.resourceUsage().maxRSS / 1024));
