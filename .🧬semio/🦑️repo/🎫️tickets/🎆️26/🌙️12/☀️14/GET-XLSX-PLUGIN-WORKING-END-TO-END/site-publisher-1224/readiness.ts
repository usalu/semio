/** 🧪 Runs the receipt-pinned XLSX browser checks required before staging the Pages directory. */
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { verifyServedReceipt } from "../xlsx-release-receipt.ts";
import { lifecycleLanes, locales, menuJourneys, workbookJourneys } from "./readiness-plan.ts";

const directory = dirname(fileURLToPath(import.meta.url));
const ticket = dirname(directory);
const url = "http://127.0.0.1:6290/";
const [serverLog, outputDirectory, receipt] = process.argv.slice(2);
if (serverLog === "--list") {
  for (const lane of lifecycleLanes) console.log(`${lane.name} ${lane.locale}`);
  for (const name of [...menuJourneys, ...workbookJourneys]) console.log(`${name} en de`);
  process.exit(0);
}
assert(serverLog && outputDirectory && /^[a-f0-9]{64}$/u.test(receipt ?? ""),
  "provide the candidate server log, output directory and release receipt SHA-256");
const out = resolve(outputDirectory);
mkdirSync(out, { recursive: true });
const matrix = join(out, "browser-matrix.json");
const startedAt = new Date().toISOString();
type LaneResult = { name: string; exitCode: number | null; signal: string | null; error?: string; milliseconds: number };
const results: LaneResult[] = [];
function record(complete: boolean, receiptVerified: boolean, passed: boolean): void {
  writeFileSync(matrix, JSON.stringify({ receiptSha256: receipt, startedAt, complete, receiptVerified, passed, results }, null, 2) + "\n");
}
record(false, false, false);
await verifyServedReceipt(url, receipt);

const python = join(process.cwd(), ".venv", process.platform === "win32" ? "Scripts" : "bin",
  process.platform === "win32" ? "python.exe" : "python");
const env = { ...process.env, XLSX_DIALECT: "transitional", XLSX_STALE_STDIO: "0", ...(existsSync(python) ? { XLSX_ORACLE_PYTHON: process.env.XLSX_ORACLE_PYTHON || python } : {}) };
const lanes = [
  ...lifecycleLanes.map(({ name, locale, touch }) => ({
    name,
    touch,
    script: join(directory, "journey.ts"),
    args: [locale, resolve(serverLog), join(out, name), receipt]
  })),
  ...menuJourneys.map(name => ({
    name,
    touch: false,
    script: join(ticket, `${name}-journey.ts`),
    args: [...(name === "profile-smoke" ? ["base", "strict", "transitional"] : []), ...locales, `--url=${url}`, `--receipt-sha256=${receipt}`]
  })),
  ...workbookJourneys.map(name => ({
    name,
    touch: false,
    script: join(ticket, "xlsx-user-journeys.ts"),
    args: [...locales, `--only=${name}`, `--url=${url}`, `--receipt-sha256=${receipt}`]
  }))
];
for (const lane of lanes) {
  const started = Date.now();
  const result = spawnSync("repo", ["tools", "exec", "--light", "bun", "--", lane.script, ...lane.args],
    { env: { ...env, XLSX_BROWSER_ENGINE: "chromium", XLSX_TOUCH: lane.touch ? "390" : "" }, stdio: "inherit" });
  results.push({ name: lane.name, exitCode: result.status, signal: result.signal, error: result.error?.message, milliseconds: Date.now() - started });
  record(false, false, false);
}
await verifyServedReceipt(url, receipt);
const passed = results.length === lanes.length && results.every(result => result.exitCode === 0);
record(true, true, passed);
assert(passed, "candidate browser verification failed");
