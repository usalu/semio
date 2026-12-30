// 🔁️ Keeps the kept audit results of rustB-audit.mjs up to date: every 20 minutes one pass over all norms at the front of the line, which reads only the norms whose sources changed.
// usage: node rustB-audit-watch.mjs   (as a child that stays attached, never detached: ends with its parent, after 16 hours or once 🗑️generated/rustB-audit-results/stop exists)
import { spawn } from "node:child_process";
import { mkdirSync, readdirSync, readFileSync, writeFileSync, existsSync, rmSync } from "node:fs";
import { join, resolve } from "node:path";

const ROOT = resolve(import.meta.dirname, "../../../../../../..");
const ARTIFACTS = join(ROOT, "✏️s/🔌️plugins/📕️norm/🗿️artifacts");
const AUDIT = join(import.meta.dirname, "rustB-audit.mjs");
const RESULTS = join(import.meta.dirname, "🗑️generated", "rustB-audit-results");
const PAUSE = 20 * 60_000;
const END = Date.now() + 16 * 3_600_000;

const PARENT = process.ppid;
const orphaned = () => process.ppid !== PARENT || PARENT === 1;
const stopped = () => orphaned() || existsSync(join(RESULTS, "stop")) || Date.now() > END;

mkdirSync(RESULTS, { recursive: true });
const owner = join(RESULTS, "watcher.pid");
try {
  process.kill(Number(readFileSync(owner, "utf8")), 0);
  console.error("rustB-audit-watch already runs");
  process.exit(0);
} catch {
  writeFileSync(owner, String(process.pid));
}
let running;
const GROUPS = process.platform !== "win32";
/** 🪦️ Ends the audit that is running and drops the pid file, however the watcher ends. */
process.on("exit", () => {
  if (running?.exitCode === null) GROUPS ? process.kill(-running.pid) : running.kill();
  rmSync(owner, { force: true });
});
for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"]) process.once(signal, () => process.exit(130));
setInterval(() => stopped() && process.exit(0), 5_000).unref();
while (!stopped()) {
  const norms = readdirSync(ARTIFACTS).map((folder) => folder.replace(/^.*\ufe0f/u, "")).filter((norm) => norm !== "handcrafted-rows");
  const code = await new Promise((done) => (running = spawn(process.execPath, [AUDIT, ...norms], { cwd: ROOT, detached: GROUPS, stdio: ["ignore", "ignore", "inherit"], env: { ...process.env, RUSTB_FIRST: "1" } })).on("close", done));
  if (code) console.error(`${new Date().toTimeString().slice(0, 8)} audit pass failed with exit ${code}`);
  for (let waited = 0; waited < PAUSE && !stopped(); waited += 10_000) await new Promise((done) => setTimeout(done, 10_000));
}
