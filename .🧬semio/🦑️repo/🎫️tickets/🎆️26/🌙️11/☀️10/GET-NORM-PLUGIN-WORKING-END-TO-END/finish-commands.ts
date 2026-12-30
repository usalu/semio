/** 🧰️ Runs the command steps of a pause run while the root Cargo workspace does not load: the two generators `repo run` would start are called directly, the rest through `repo schema`.
 *
 * What a command changed in the sources is journaled below `<run>/generated/<step>`, as `build-pause-verify.ts` reads it; paths the replica recorded meanwhile are only named.
 * It books itself with `repo capacity run` (900 MB) unless it already runs under a grant. A failing `-check` step is reported and the remaining steps still run; any other failing step stops.
 * `bun finish-commands.ts <run folder> [--from=<step>]`
 */
import { spawnSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, statSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { join, resolve } from "node:path";
import { expected, replicaPaths, sha } from "./build-pause-verify";

const LIVE = resolve(import.meta.dirname, "../../../../../../..");
const NORM = "✏️s/🔌️plugins/📕️norm";

export function changed(before: ReadonlyMap<string, string>, after: ReadonlyMap<string, string>): string[] {
  return [...new Set([...before.keys(), ...after.keys()])].filter((path) => before.get(path) !== after.get(path)).sort();
}

/** 🛑️ How a step ended and whether the steps after it may run: a check only judges, so its failure stops nothing. */
export function ended(step: string, status: number | null, signal: string | null): { readonly line: string; readonly stops: boolean } {
  const killed = signal ?? (status !== null && status > 128 ? `exit ${status}` : null);
  if (killed) return { line: `ENDED from outside (${killed}, the memory guard ends a run above its booking)`, stops: true };
  return status === 0 ? { line: "ran    ", stops: false } : { line: "FAILED ", stops: !step.endsWith("-check") };
}

function stamps(): Map<string, string> {
  const listed = spawnSync("git", ["--no-optional-locks", "ls-files", "-z", "-co", "--exclude-standard", "--", "✏️s", "🧰️framework", "🌎️hub"], { cwd: LIVE, encoding: "utf8", maxBuffer: 1 << 29 }).stdout.split("\0");
  const found = new Map<string, string>();
  for (const path of listed) {
    const state = path ? statSync(join(LIVE, path), { throwIfNoEntry: false }) : undefined;
    if (state?.isFile()) found.set(path, `${state.mtimeMs} ${state.size}`);
  }
  return found;
}

const evaluated = (code: string) => [process.execPath, "-e", code];
const module = (path: string) => JSON.stringify(join(LIVE, path));
const STEPS: [string, string[]][] = [
  ["second-taxonomy", evaluated(`const m=await import(${module("🌎️hub/🧩️compositions/📕️norm/🧪️tests/🔬️rust-package-commands/🟦️.ts")});m.runMutationLeafTaxonomyGenerateScript({root:${module("🌎️hub/🧩️compositions/📕️norm/📦️packages/🦀️rust")},repoRoot:${JSON.stringify(LIVE)}})`)],
  ["second-schema-generate", ["repo", "schema", "generate"]],
  ["second-dsl-index", evaluated(`const m=await import(${module("🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🧪️tests/🔬️rust-package-commands/🟦️.ts")});console.log(JSON.stringify(m.applySchemaIndexShardsV1(${JSON.stringify(LIVE)})))`)],
  ["second-schema-index-check", ["repo", "schema", "generate", "--check"]],
  ["second-twins", ["repo", "schema", "twins", "generate"]],
  ["second-twins-check", ["repo", "schema", "twins", "check", "--under", NORM]],
];

function main(argv: string[]): number {
  const run = resolve(argv[0]!), from = argv.find((arg) => arg.startsWith("--from="))?.slice(7);
  const runs = [join(homedir(), "build-pause", "unused"), run];
  let failed = 0;
  for (const [step, command] of STEPS.slice(Math.max(0, STEPS.findIndex(([id]) => id === from)))) {
    const started = Date.now(), before = stamps(), journaled = expected(runs).files;
    const ran = spawnSync(command[0]!, command.slice(1), { cwd: LIVE, encoding: "utf8", maxBuffer: 1 << 29 });
    writeFileSync(join(run, `${step}.log`), `${ran.stdout}${ran.stderr}`);
    const foreign = replicaPaths(LIVE, started), moved = changed(before, stamps());
    const own = step.endsWith("-check") ? [] : moved.filter((path) => !foreign.has(path));
    const folder = join(run, "generated", step);
    mkdirSync(folder, { recursive: true });
    if (!step.endsWith("-check")) writeFileSync(join(folder, "manifest.json"), JSON.stringify({ order: Date.now(), kept: own.map((path, index) => {
      const after = sha(join(LIVE, path));
      if (after) copyFileSync(join(LIVE, path), join(folder, `${index}.after`));
      return { path, before: journaled.get(path)?.after ?? null, after };
    }) }));
    if (foreign.size) for (const path of moved.filter((one) => foreign.has(one))) console.log(`        replica: ${path}`);
    const end = ended(step, ran.status, ran.signal);
    console.log(`${end.line} ${step}: ${own.length} files changed, ${moved.length - own.length} left to others, ${((Date.now() - started) / 1000).toFixed(0)} s`);
    if (ran.status !== 0) {
      failed++;
      console.log(`${ran.stdout}${ran.stderr}`.split("\n").filter((line) => line.trim() && !/capacity\]|\[schema\] (scope|module|file)/.test(line)).slice(-12).join("\n"));
      if (end.stops) return 1;
    }
  }
  return failed ? 1 : 0;
}

/** 🎟️ The exit of this script under a capacity grant, booking one when it has none. */
function booked(argv: string[]): number {
  if (process.env.SEMIO_HOST_CAPACITY_GRANT) return main(argv);
  console.log("booking 900 MB with repo capacity run");
  const ran = spawnSync("repo", ["--language=en", "capacity", "run", "--memory=900", "--", process.execPath, import.meta.filename, ...argv], { cwd: LIVE, stdio: "inherit" });
  if (ran.status !== 0) console.log(`the booked run ended with ${ran.signal ?? `exit ${ran.status}`}: ${ran.status === 75 ? "not admitted, run it again" : "see the lines above"}`);
  return ran.status ?? 1;
}

if (import.meta.main) process.exit(booked(process.argv.slice(2)));
