import {closeSync, mkdirSync, openSync, readFileSync, renameSync, writeFileSync} from "node:fs";
import {join, resolve} from "node:path";
import {randomUUID} from "node:crypto";

const scripts = ["journey", "features", "revert", "history", "clipboard"] as const;
const tongues = ["en", "de"] as const;
const browserSteps = scripts.flatMap(script => tongues.map(locale => ({name: script + "-" + locale, script, locale})));
const buildSteps = new Map([
  ["gate-rs-check", ["run", "@semio-tech/stdio-xlsx-rs:check", "--language=en"]],
  ["gate-rs-test", ["run", "@semio-tech/stdio-xlsx-rs:test", "--language=en"]],
  ["gate-rs-quick", ["run", "@semio-tech/stdio-xlsx-rs:test", "--language=en"]],
  ["gate-rs-sqlite", ["run", "@semio-tech/stdio-xlsx-rs:test-snapshot-sqlite", "--language=en"]],
  ["gate-ts-check", ["run", "@semio-tech/stdio-xlsx:check", "--language=en"]],
  ["gate-ts-test", ["run", "@semio-tech/stdio-xlsx:test", "--language=en"]],
  ["contract", ["test-file", "--language=en", "✏️s/🔌️plugins/🗄️stdio/🧪️tests/🎯️artifact-acceptance/🧪️contract/🟦️.ts"]],
]);
const allSteps = [...buildSteps.keys(), ...browserSteps.map(step => step.name)];
const root = resolve(import.meta.dir, "../../../../../../..");
const out = join(import.meta.dir, "🗑️generated", "acceptance-runs");
const latest = join(out, "latest.json");

interface StepResult {
  readonly name: string;
  readonly exitCode: number;
  readonly seconds: number;
  readonly command: readonly string[];
}
interface AcceptanceRun {
  readonly id: string;
  readonly serve: string;
  readonly startedAt: string;
  readonly complete: boolean;
  readonly results: StepResult[];
}

/** 🧾 Keeps each verdict tied to a single run and target. */
function verdict(run: AcceptanceRun): number {
  const passed = new Set(run.results.filter(result => result.exitCode === 0).map(result => result.name));
  const pending = allSteps.filter(step => !passed.has(step));
  console.log(run.serve + " " + run.id);
  if (pending.length > 0) console.log("Failed or missing " + pending.join(", "));
  return run.complete && pending.length === 0 ? 0 : 1;
}

async function main(args: readonly string[]): Promise<number> {
  const [target, ...requested] = args;
  if (target === "--verdict" && requested.length === 0) {
    return verdict(JSON.parse(readFileSync(latest, "utf8")) as AcceptanceRun);
  }
  if (!target) throw new Error("Provide the served S URL or --verdict");
  const serve = new URL(target);
  if (serve.protocol !== "http:" && serve.protocol !== "https:") throw new Error("The served S URL must use HTTP or HTTPS");
  const names = requested.length > 0 ? requested : allSteps;
  for (const name of names) if (!allSteps.includes(name)) throw new Error("Unknown acceptance step " + name);
  if (new Set(names).size !== names.length) throw new Error("Each acceptance step may run once per invocation");
  const memory = Number(process.env.E2E_MEMORY ?? 1536);
  if (!Number.isSafeInteger(memory) || memory < 1) throw new Error("E2E_MEMORY must be a positive whole number");

  const id = Date.now() + "-" + randomUUID().slice(0, 8);
  const startedAt = new Date().toISOString();
  const directory = join(out, id);
  const report: AcceptanceRun = {id, serve: serve.href, startedAt, complete: false, results: []};
  mkdirSync(directory, {recursive: true});
  let child: ReturnType<typeof Bun.spawn> | undefined;
  let interrupted = false;
  const cancel = () => {
    interrupted = true;
    child?.kill();
  };
  process.once("SIGINT", cancel);
  process.once("SIGTERM", cancel);
  function persist(data: AcceptanceRun) {
    writeFileSync(join(directory, "run.json"), JSON.stringify(data, null, 2) + "\n");
  }
  try {
    for (const name of names) {
      if (interrupted) break;
      const browser = browserSteps.find(step => step.name === name);
      const command = browser
        ? ["repo", "scheduler", "run", "--class=test", "--peak-mb=" + memory, "--language=en", "--",
           "repo", "tools", "exec", "--light", "bun", "--", join(import.meta.dir, "e2e-" + browser.script + ".ts"), browser.locale, serve.href]
        : ["repo", ...buildSteps.get(name)!];
      const log = openSync(join(directory, name + ".log"), "w");
      const time = Date.now();
      try {
        child = Bun.spawn(command, {
          cwd: root,
          env: {...process.env, ...(name === "gate-rs-quick" ? {SEMIO_TEST_LEVEL: "quick"} : {})},
          stdin: "ignore",
          stdout: log,
          stderr: log,
        });
      } finally {
        closeSync(log);
      }
      const exitCode = await child.exited;
      child = undefined;
      report.results.push({name, exitCode, seconds: (Date.now() - time) / 1000, command});
      persist(report);
      console.log(name + " exit=" + exitCode);
    }
    const result = {...report, complete: !interrupted && report.results.length === names.length};
    persist(result);
    const pointer = join(out, id + ".json");
    writeFileSync(pointer, JSON.stringify(result, null, 2) + "\n", {flag: "wx"});
    renameSync(pointer, latest);
    if (interrupted) return 130;
    return requested.length === 0 ? verdict(result) : report.results.find(result => result.exitCode !== 0)?.exitCode ?? 0;
  } finally {
    child?.kill();
    process.off("SIGINT", cancel);
    process.off("SIGTERM", cancel);
  }
}

if (import.meta.main) {
  try {
    process.exitCode = await main(process.argv.slice(2));
  } catch (error) {
    console.error(error instanceof Error ? error.message : String(error));
    process.exitCode = 2;
  }
}
