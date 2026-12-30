/** 📊️ Loads every kept record of a folder on one site and prints one table: work items of the load's own counter, guest
 * receipts, admission, load progress and the time until all blocks are shown. One browser per record, so run it through the
 * lock: `sh 🚦️browser-turn.sh 0 <lane> env SEMIO_PROBE_URL=<site> node 🐍️replay-table.mjs <records folder> [name…]`. */
import { execFileSync } from "node:child_process";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

const [folder, ...only] = process.argv.slice(2);
const names = readdirSync(folder).filter((file) => file.endsWith(".json") && (only.length === 0 || only.some((name) => file.startsWith(name)))).sort((left, right) => left.localeCompare(right, "en", { numeric: true }));
const rows = [];
for (const file of names) {
  const label = `table-${file.replace(/\.json$/u, "")}`;
  const report = join(import.meta.dirname, "🗑️generated", "verify", label);
  let failed = "";
  try {
    execFileSync(process.execPath, [join(import.meta.dirname, "🐍️reload-profile.mjs")], { env: { ...process.env, RECORD: join(folder, file), LABEL: label, ROUNDS: "1", NOTRACE: "1", RELOAD_MS: process.env.RELOAD_MS ?? "900000" }, stdio: "pipe", timeout: 1_200_000 });
  } catch (error) {
    failed = String(error.stdout ?? error.message).split("\n").find((line) => line.startsWith("FAIL")) ?? "did not finish";
  }
  try {
    const kept = JSON.parse(readFileSync(join(report, "first.tap.json"), "utf8"));
    const phase = (name) => kept.phases.find((entry) => entry.phase === name);
    const counted = kept.samples.flatMap(([, bars]) => bars.map((bar) => bar[3])).filter((text) => /\d+ of \d+/u.test(text)).at(-1);
    const load = ["decode", "replay"].map(phase).filter(Boolean);
    rows.push({
      record: file.replace(/\.json$/u, ""),
      items: counted ? Number(/of (\d+)/u.exec(counted)[1]) : null,
      receipts: kept.tap.filter((entry) => entry[4] === "original-turn-receipt").length,
      "admission s": ((phase("admission")?.ms ?? 0) / 1000).toFixed(1),
      "load progress s": (load.reduce((sum, entry) => sum + entry.ms, 0) / 1000).toFixed(1),
      "shown after s": kept.marks.allBlocks === undefined ? "never" : (kept.marks.allBlocks / 1000).toFixed(1),
      note: failed.slice(0, 80),
    });
  } catch {
    rows.push({ record: file.replace(/\.json$/u, ""), note: failed.slice(0, 120) || "no measurement" });
  }
  console.log(JSON.stringify(rows.at(-1)));
}
console.table(rows);
