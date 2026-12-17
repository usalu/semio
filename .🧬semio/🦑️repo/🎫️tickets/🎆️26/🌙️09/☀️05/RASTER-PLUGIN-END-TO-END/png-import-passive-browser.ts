import { plugin } from "bun";
import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import assert from "node:assert/strict";

const target = join(import.meta.dir, "🔬️raster-browser-workflow.ts");
let source = await readFile(target, "utf8");
function insert(anchor: string, replacement: string) {
  assert.equal(source.split(anchor).length, 2, "Expected unique workflow anchor");
  source = source.replace(anchor, replacement);
}
insert('  const started = performance.now();\n  await chooser.setFiles',
  '  const pageImportStarted = await page.evaluate(() => performance.now());\n  const started = performance.now();\n  await chooser.setFiles');
const published = '  console.log("[STAGE] PNG import published", { width, encodedBytes: image.length, elapsedMs: Math.round(performance.now() - started) });';
insert(published, published + `
  const hostTiming = await page.evaluate(started => ({
    started,
    sampled: performance.now(),
    hops: performance.getEntriesByType("measure").filter(entry => entry.startTime >= started && entry.name.startsWith("semio.hop.")).map(entry => {
      const row = entry as PerformanceMeasure;
      return {name: row.name, actionId: row.detail?.actionId, startTime: row.startTime, duration: row.duration, failed: row.detail?.failed};
    }),
  }), pageImportStarted);
  const groups = new Map<string, {name:string; actionId:string; count:number; sum:number; first:number; last:number; max:number; failed:number}>();
  for (const row of hostTiming.hops) {
    const actionId = typeof row.actionId === "string" ? row.actionId : "";
    const key = JSON.stringify([row.name, actionId]);
    const prior = groups.get(key);
    if (prior) {
      prior.count++; prior.sum += row.duration;
      prior.first = Math.min(prior.first, row.startTime);
      prior.last = Math.max(prior.last, row.startTime + row.duration);
      prior.max = Math.max(prior.max, row.duration);
      prior.failed += Number(Boolean(row.failed));
    } else groups.set(key, { name:row.name, actionId, count:1, sum:row.duration, first:row.startTime, last:row.startTime + row.duration, max:row.duration, failed:Number(Boolean(row.failed)) });
  }
  console.log("[IMPORT PASSIVE]", JSON.stringify({width, encodedBytes:image.length, started:hostTiming.started, sampled:hostTiming.sampled, browserElapsedMs:hostTiming.sampled-hostTiming.started, rows:hostTiming.hops.length, groups:[...groups.values()]}));
`);
const oracle = '  console.log("[STAGE] independent PNG pixel oracle passed");';
insert(oracle, oracle + `
  await browser.close();
  await rm(downloadsPath, { recursive: true, force: true });
  process.exit(0);
`);
new Bun.Transpiler({ loader: "ts" }).transformSync(source);
if (process.argv.includes("--check")) {
  console.log("Passive PNG import fixture anchors and syntax verified");
  process.exit(0);
}
assert(process.argv[2]?.startsWith("http://127.0.0.1:"), "Provide normal React preview URL");
await plugin({
  name: "raster-import-passive",
  setup(build) {
    build.onLoad({filter: /raster-browser-workflow[.]ts$/}, () => ({contents:source, loader:"ts", resolveDir:dirname(target)}));
  },
});
await import(target);
