/** 🚦️ One command for the first build of the next component: times (diagnostics off), then counters of 20 walls (diagnostics on), then one table against 1223e.
 *
 * From the repository root: `repo tools exec --light bun -- <this file> --url <origin> [--component <name>]`. */
import { spawn } from "node:child_process";
import { readFile, writeFile } from "node:fs/promises";
import { loadavg } from "node:os";
import { join } from "node:path";
import baseline from "./ccx-1223e.json";
import { report, type Raw } from "./ccx-report.ts";

const argv = process.argv.slice(2);
const option = (name: string) => { const at = argv.indexOf(`--${name}`); return at < 0 ? "" : (argv[at + 1] ?? ""); };
const url = option("url"), component = option("component");
if (!url) throw new Error("--url is required");
const stamp = new Date().toISOString().replace(/[:.]/gu, "-");
let cancelled = false;
for (const signal of ["SIGINT", "SIGTERM"] as const) process.on(signal, () => { cancelled = true; });

const pass = async (name: string, extra: string[]): Promise<Raw> => {
  const out = join(import.meta.dir, "..", "🗑️generated", "targets", `${stamp}-${name}.json`);
  if (cancelled) return { url, samples: [], notes: ["not run: cancelled"] };
  console.log(`\n=== ${name} pass | load ${loadavg()[0]!.toFixed(1)}`);
  await new Promise<void>((done, fail) => spawn(process.execPath, [join(import.meta.dir, "targets.ts"), "--url", url, "--walls", "20", "--out", out, ...(component ? ["--component", component] : []), ...extra], { stdio: "inherit" }).on("error", fail).on("close", () => done()));
  return readFile(out, "utf8").then((text) => JSON.parse(text) as Raw, () => ({ url, samples: [], notes: [`the ${name} pass left no result file`] }));
};

const times = await pass("times", ["--only", "open,tool,wall"]);
const counters = await pass("counters", ["--only", "wall", "--diagnostics", "1"]);
const table = join(import.meta.dir, "..", `ccx-measurement-${stamp}.md`);
await writeFile(table, report(times, counters, baseline));
console.log(`\ntable: ${table}`);
process.exit(cancelled || !times.samples.length || !counters.samples.length ? 1 : 0);
