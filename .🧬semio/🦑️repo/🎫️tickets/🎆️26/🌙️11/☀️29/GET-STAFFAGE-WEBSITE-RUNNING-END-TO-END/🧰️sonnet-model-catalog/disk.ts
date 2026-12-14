/** Measures the disk a unit needs: bun disk.ts <asset> [consumed]  (peak bytes of the export directory, polled, and the bytes at the end) */
import { mkdtempSync, readdirSync, rmSync, statSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { exportModels } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/📦️batch/🟦️.ts";
const size = (d: string): number => readdirSync(d, { withFileTypes: true }).reduce((n, e) => { try { return n + (e.isDirectory() ? size(join(d, e.name)) : statSync(join(d, e.name)).size); } catch { return n; } }, 0);
const dir = mkdtempSync(join(tmpdir(), "staffage-disk-"));
let peak = 0;
const timer = setInterval(() => { peak = Math.max(peak, size(dir)); }, 200);
const t = performance.now();
try {
  await exportModels({ style: "realistic", out: dir, assets: [process.argv[2]!], views: ["light-solid", "thermal", "forces"], ...(process.argv[3] === "consumed" ? { consumed: true } : {}) });
  console.log(JSON.stringify({ asset: process.argv[2], consumed: process.argv[3] === "consumed", seconds: Math.round((performance.now() - t) / 100) / 10, peakMB: Math.round(peak / 1e6), endMB: Math.round(size(dir) / 1e6) }));
} finally { clearInterval(timer); rmSync(dir, { recursive: true, force: true }); }
