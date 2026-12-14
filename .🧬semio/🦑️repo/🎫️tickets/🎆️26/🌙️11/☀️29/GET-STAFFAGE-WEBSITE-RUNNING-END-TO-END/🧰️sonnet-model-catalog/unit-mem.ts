/** Memory of one unit of the sweep, second by second: bun unit-mem.ts <unit id> [limit MB]  (rss, heap, external, array buffers; ends the process above the limit) */
import { readdirSync, statSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import budget from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🧊️model-catalog-budget/🔣️.json" with { type: "json" };
import plan from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🧊️model-catalog-plan/🔣️.json" with { type: "json" };
import { assetPathsFromFiles, readStreamedAsset } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { unitsOf, type PlanAsset } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️model-catalog/🧮️units/🟦️.ts";
import { checkUnit } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️model-catalog/🔬️unit/🟦️.ts";
const id = process.argv[2]!;
const limit = Number(process.argv[3] ?? 2800);
const unit = unitsOf(plan.assets as unknown as Record<string, PlanAsset>, budget).find((u) => u.id === id)!;
const entry = (await assetPathsFromFiles()).find((e) => e.folder === unit.asset)!;
const { asset } = await readStreamedAsset(entry);
const started = performance.now();
const mb = (n: number): number => Math.round(n / 1e6);
const disk = (): string => {
  const sizes: number[] = [];
  const walk = (d: string): void => { for (const e of readdirSync(d, { withFileTypes: true })) { const p = join(d, e.name); if (e.isDirectory()) walk(p); else sizes.push(statSync(p).size); } };
  try { for (const e of readdirSync(tmpdir())) if (e.startsWith(`staffage-models-${process.pid}-`)) walk(join(tmpdir(), e)); } catch {}
  return `files ${sizes.length} total ${mb(sizes.reduce((a, b) => a + b, 0))} MB largest ${mb(Math.max(0, ...sizes))} MB`;
};
setInterval(() => {
  const m = process.memoryUsage();
  console.log(`[mem] ${Math.round((performance.now() - started) / 1000)}s rss ${mb(m.rss)} heap ${mb(m.heapUsed)} external ${mb(m.external)} buffers ${mb(m.arrayBuffers)} ${disk()}`);
  if (mb(m.rss) > limit) { console.log(`[mem] over ${limit} MB, ended`); process.exit(3); }
}, 1000);
try { await checkUnit(unit, asset); console.log(`[mem] ${id} green ${Math.round((performance.now() - started) / 1000)} s`); } catch (e) { console.log(`[mem] ${id} red ${(e as Error).message.slice(0, 300)}`); }
process.exit(0);
