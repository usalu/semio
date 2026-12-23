import { writeFileSync } from "node:fs";
import { constrainDrag, generatorSegments, GENERATOR_DEFAULTS } from "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧮️geometry/🌟️generators/🟦️.ts";
import { fitStroke } from "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧮️geometry/〰️fitting/🟦️.ts";

const round = (value: unknown) => JSON.parse(JSON.stringify(value, (_, v) => typeof v === "number" ? Math.round(v * 1e9) / 1e9 : v));
const line = (value: unknown[]) => "[\n" + value.map(entry => "  " + JSON.stringify(round(entry))).join(",\n") + "\n]\n";

const drags = [
  ["free-box", "shapeRect", [10, 20], [50, 30], false, false],
  ["square-box", "shapeRect", [10, 20], [50, 30], true, false],
  ["square-box-up-left", "shapeEllipse", [10, 20], [-30, 15], true, false],
  ["centred-box", "shapeStar", [10, 20], [50, 30], false, true],
  ["centred-square", "shapeArc", [0, 0], [-4, 10], true, true],
  ["line-45", "shapeLine", [0, 0], [10, 9], true, false],
  ["line-90-centred", "shapeLine", [5, 5], [6, -15], true, true],
].map(([name, utility, start, end, constrained, centered]) => ({ name, utility, start, end, constrained, centered, expected: constrainDrag(utility as string, start as [number, number], end as [number, number], constrained as boolean, centered as boolean) }));

const shapes = ([
  ["rounded-rect", "shapeRoundedRect", [0, 0], [100, 60], {}],
  ["rounded-rect-pill", "shapeRoundedRect", [100, 60], [0, 0], { cornerRadius: 500 }],
  ["rounded-rect-sharp", "shapeRoundedRect", [0, 0], [40, 40], { cornerRadius: 0 }],
  ["hexagon", "shapeRegularPolygon", [0, 0], [100, 100], {}],
  ["triangle-stretched", "shapeRegularPolygon", [0, 0], [200, 100], { polygonSides: 3 }],
  ["star-five", "shapeStar", [0, 0], [100, 100], {}],
  ["star-eight-thin", "shapeStar", [-50, -50], [50, 50], { starPoints: 8, starInnerRatio: 0.2 }],
  ["arc-three-quarter", "shapeArc", [0, 0], [100, 100], {}],
  ["arc-full-ellipse", "shapeArc", [0, 0], [120, 80], { arcSweep: 360 }],
  ["arc-small", "shapeArc", [0, 0], [100, 100], { arcSweep: 30 }],
  ["spiral-three", "shapeSpiral", [0, 0], [200, 200], {}],
  ["spiral-half", "shapeSpiral", [0, 0], [100, 50], { spiralTurns: 0.5 }],
  ["too-small", "shapeStar", [0, 0], [0.5, 0.5], {}],
] as const).map(([name, utility, start, end, options]) => ({ name, utility, start, end, options: { ...GENERATOR_DEFAULTS, ...options }, expected: generatorSegments(utility, [...start], [...end], { ...GENERATOR_DEFAULTS, ...options }) }));

const sample = (count: number, at: (t: number) => [number, number]) => Array.from({ length: count + 1 }, (_, i) => at(i / count).map(v => Math.round(v * 1000) / 1000) as [number, number]);
const polyline = (vertices: [number, number][], per: number) => vertices.slice(1).flatMap((to, i) => sample(per, t => [vertices[i]![0] + (to[0] - vertices[i]![0]) * t, vertices[i]![1] + (to[1] - vertices[i]![1]) * t]).slice(i === 0 ? 0 : 1));
const strokes = ([
  ["straight", sample(20, t => [t * 100, t * 40]), 2, 8],
  ["right-angle", polyline([[0, 0], [80, 0], [80, 80]], 20), 2, 8],
  ["circle-closed", sample(90, t => [50 * Math.cos(t * Math.PI * 1.98), 50 * Math.sin(t * Math.PI * 1.98)]), 1, 8],
  ["square-closed", polyline([[0, 0], [60, 0], [60, 60], [0, 60], [0, 1]], 15), 1.5, 8],
  ["long-wave", sample(600, t => [t * 900, 60 * Math.sin(t * Math.PI * 8)]), 2, 8],
  ["jitter", sample(60, t => [t * 120 + (Math.round(t * 60) % 2 ? 0.3 : -0.3), 20 * Math.sin(t * Math.PI)]), 2, 8],
  ["click", [[5, 5]] as [number, number][], 2, 8],
] as const).map(([name, samples, tolerance, closeRadius]) => ({ name, tolerance, closeRadius, samples, expected: fitStroke(samples as [number, number][], tolerance, closeRadius) }));

writeFileSync("/Users/ueli/Documents/semio/✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧮️geometry/🌟️generators/🔣️.json", "{\n\"drags\": " + line(drags).trimEnd() + ",\n\"shapes\": " + line(shapes).trimEnd() + "\n}\n");
writeFileSync("/Users/ueli/Documents/semio/✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧮️geometry/〰️fitting/🔣️.json", line(strokes));
for (const stroke of strokes) console.log(stroke.name, stroke.samples.length, stroke.expected?.length ?? null, stroke.expected?.at(-1)?.kind);
