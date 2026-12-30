/** ⏱️ Measures the seconds of every unit (asset and scale) of the three-views sweep, one part of several: `$BUN time-views.ts <part from 0> <parts> [<file with units already measured>]`; one line per unit `<asset>/<scale> <seconds> <findings>`. The times are the `measured` values of the fixture `🧊️three-views-budget`. */
import { existsSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
const STAFFAGE = resolve(import.meta.dir, "../../../../../../..", "🎓️teaching/🏛️architecture/🧍️staffage");
const { authoredScales, catalog, catalogIds, consistency, defaultState, sweep, extentOf } = await import(join(STAFFAGE, "🧪️tests/🧰️support/🧊️three-views/🟦️.ts"));
const done = new Set(process.argv[4] !== undefined && existsSync(process.argv[4]) ? readFileSync(process.argv[4], "utf8").split("\n").map((line) => line.split(" ")[0]) : []);
const [part, parts] = [Number(process.argv[2]), Number(process.argv[3])];
for (const [index, id] of (catalogIds() as string[]).entries()) {
  if (index % parts !== part) continue;
  const asset = catalog([id])[0];
  for (const scale of authoredScales(asset)) {
    if (done.has(`${id}/${scale}`)) continue;
    const started = performance.now();
    const found = [...sweep(asset, scale, (_: string, state: any) => { if (state) for (const view of ["elevation", "front", "plan"]) extentOf(state.shapes[view]); }), ...consistency(asset, scale, defaultState(asset, scale))];
    console.log(`${id}/${scale} ${((performance.now() - started) / 1000).toFixed(2)} ${[...new Set(found.map((f: any) => f.check))].join(",")}`);
  }
}
console.log("PARTDONE");
