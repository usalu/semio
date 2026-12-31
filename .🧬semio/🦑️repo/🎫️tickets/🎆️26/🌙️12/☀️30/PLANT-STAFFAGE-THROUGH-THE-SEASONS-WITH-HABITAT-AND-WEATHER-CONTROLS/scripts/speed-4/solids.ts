/* the fixture solids of the paper deviation: segments, triangles, bound, and outlines on paper (json to stdout) for solids.py; runs with plain node */
import { readFileSync } from "node:fs";
const R = "/Users/ueli/Documents/semio";
const K = `${R}/🧰️framework/🔨️modules/🧊️3d/🗿️model`;
const { tessellateSolid } = await import(`${K}/🔺️tessellation/🧱️solid/🟦️.ts`);
const { tessellateWithin } = await import(`${K}/🔺️tessellation/🎯️deviation/🟦️.ts`);
const data = JSON.parse(readFileSync(`${R}/🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🚀️season-performance/🔣️.json`, "utf8"));
const { solids, turns, fineSegments } = data.paperDeviation;
const e = Math.asin(1 / Math.sqrt(3)), a = Math.PI / 4, n = 1 / Math.cos(e);
const right = [Math.cos(a), 0, -Math.sin(a)], up = [-Math.sin(a) * Math.sin(e), Math.cos(e), -Math.cos(a) * Math.sin(e)];
const mm = (n * 1000) / 50, chordM = 0.001 / n;
for (const { triangles: ceiling, ...solid } of solids) {
  const made = tessellateWithin(solid, chordM), fine = tessellateSolid(solid, { chordM: 0, minSegments: fineSegments, maxSegments: fineSegments });
  const views = turns.map(({ axis: [x, y, z], deg }: { axis: number[]; deg: number }) => {
    const c = Math.cos((deg * Math.PI) / 180), s = Math.sin((deg * Math.PI) / 180), t = 1 - c;
    const m = [[t * x! * x! + c, t * x! * y! - s * z!, t * x! * z! + s * y!], [t * x! * y! + s * z!, t * y! * y! + c, t * y! * z! - s * x!], [t * x! * z! - s * y!, t * y! * z! + s * x!, t * z! * z! + c]];
    const map = [right, up].map((to) => [0, 1, 2].map((k) => mm * (to[0]! * m[0]![k]! + to[1]! * m[1]![k]! + to[2]! * m[2]![k]!)));
    const flat = (g: { positions: number[]; indices: number[] }) => ({ points: Array.from({ length: g.positions.length / 3 }, (_, i) => map.flatMap((row) => [row[0]! * g.positions[3 * i]! + row[1]! * g.positions[3 * i + 1]! + row[2]! * g.positions[3 * i + 2]!])).flat(), indices: g.indices });
    return { made: flat(made), fine: flat(fine) };
  });
  console.log(JSON.stringify({ id: solid.id, convex: ["ellipsoid", "capsule", "box"].includes(solid.kind), triangles: made.indices.length / 3, ceiling, views }));
}
