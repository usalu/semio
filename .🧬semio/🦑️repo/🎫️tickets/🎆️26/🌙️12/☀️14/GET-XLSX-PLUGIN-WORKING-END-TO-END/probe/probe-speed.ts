/** ⏱️ The speed journey at the given row counts (10 columns). Usage: `bun probe-speed.ts rows...` */
import { join } from "node:path";
import { speed, writeSpeed, type SpeedRow } from "../xlsx-feature-speed.ts";

const record: SpeedRow[] = [];
for (const rows of process.argv.slice(2).map(Number)) {
  await speed(rows, record)("en", `speed-${rows * 10}`, join(import.meta.dir, `../🗑️generated/pane/speed-${rows * 10}`)).catch((error) => console.log(`[probe] ${rows * 10} stopped: ${String(error).slice(0, 300)}`));
  writeSpeed(record, join(import.meta.dir, "../🗑️generated/pane"));
}
for (const row of record) console.log(`[probe] ${row.cells} ${row.step}: ${row.milliseconds} ms ${row.timeline?.longestTasks.slice(0, 2).join("/") ?? ""} ${row.timeline?.slowestGaps[0] ?? ""}`);
