/** 🎣️ Captures the polygon sets the union fails on, as handed to it: `bun capture.ts <out.json>` over the named states of the published assets. */
import { writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
const S = resolve(import.meta.dir, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const { catalog, queries } = await import(join(S, "🧪️tests/🧰️support/🧊️three-views/🟦️.ts"));
const { evaluate } = await import(join(S, "🔨️modules/🧮️evaluation/🟦️.ts"));
const wanted: [string, RegExp][] = [["parent-with-stroller", /clip kerb-tilt-up @1\.20/], ["person-pushing-bicycle", /pose walk-/]];
const out: any[] = [];
for (const [id, pattern] of wanted) {
  for (const { name, query } of queries(catalog([id])[0]).filter((entry: any) => pattern.test(entry.name))) {
    const started = performance.now();
    try { evaluate(catalog([id])[0], query, { kind: "scale", scale: { denominator: 50 } }); }
    catch (error: any) {
      out.push({ name: `${id} ${name}`, polygons: error.input.map((ring: any[]) => ring.map((p) => [p.x, p.y])) });
      console.log(id, name, error.polygons, (performance.now() - started).toFixed(0));
    }
  }
}
writeFileSync(process.argv[2]!, JSON.stringify(out));
