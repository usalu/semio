/** usage: bun sweep-all.ts <out.json> : every finding of every catalog asset, collected (the sweep of the case without stopping), written after every 10 assets */
import { writeFileSync } from "node:fs";
import { assetPathsFromFiles } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { sweepFindings } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️catalog-silhouette/🟦️.ts";
const out = process.argv[2]!;
const entries = await assetPathsFromFiles();
const all: string[] = [];
const times: Record<string, number> = {};
for (let i = 0; i < entries.length; i++) {
  const t0 = performance.now();
  const { findings } = await sweepFindings([entries[i]!]);
  times[entries[i]!.folder] = Math.round((performance.now() - t0) / 100) / 10;
  all.push(...findings);
  if (i % 10 === 9 || i === entries.length - 1) writeFileSync(out, JSON.stringify({ done: i + 1, of: entries.length, findings: all, seconds: times }, null, 1));
}
process.exit(0);
