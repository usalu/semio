#!/usr/bin/env repo
import { evaluate } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { authoredScales, catalog, queries } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🧊️three-views/🟦️.ts";
const asset = catalog(["volleyball-player"])[0]!;
const rows: unknown[] = [];
for (const scale of authoredScales(asset)) {
  const q = queries(asset);
  const per: Record<string, number> = {};
  for (const { name, query } of q) { const t = performance.now(); evaluate(asset, query, { kind: "scale", scale: { denominator: scale } }); per[name] = Math.round(performance.now() - t); }
  rows.push({ scale, queries: q.length, top: Object.entries(per).sort((a, b) => b[1] - a[1]).slice(0, 4), totalMs: Object.values(per).reduce((a, b) => a + b, 0) });
}
console.log(JSON.stringify(rows));
