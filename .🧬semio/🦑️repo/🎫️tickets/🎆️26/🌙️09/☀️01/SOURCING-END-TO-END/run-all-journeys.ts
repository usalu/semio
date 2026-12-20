import { closeSync, openSync, writeSync } from "node:fs";
import { appendFile, lstat, mkdir, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { readHostCapacityPlanV1, readLiveHostGrantV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts";

import { BUILD_HOST_CAPACITY_POLICY_V1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🎛️control/🟦️.ts";
import { systemAncestryV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🪪️agent-sessions/🧭️ancestry/🟦️.ts";

const roster = ["journey", "editing", "history", "surfaces", "collaboration", "operations"];
type Environment = Record<string, string | undefined>;

function inheritedJourneyFunding(env: Environment): boolean {
  const plan = readHostCapacityPlanV1(env);
  const grant = plan && readLiveHostGrantV1(env, plan.id, BUILD_HOST_CAPACITY_POLICY_V1);
  return Boolean(grant && !grant.quiet && grant.lentSinceMs === undefined
    && systemAncestryV1(process.platform, process.pid, 32).some(row => row.pid === grant.pid));
}

export function planJourneys(args: string[], inherited: Environment, here: string, out: string, bun: string, fundedByParent = inheritedJourneyFunding(inherited)) {
  const env = { ...inherited };
  if (!args.length) delete env.STEPS;
  return (args.length ? args : roster).map(name => {
    const file = name === "journey" ? "sourcing-journey" : `journey-${name}`;
    const memory = (name === "history" ? env.HISTORY_MEMORY : env.JOURNEY_MEMORY) || (name === "history" ? "4096" : "3072");
    const journey = [bun, join(here, `${file}.ts`), ...(env.LANGS || "en de").trim().split(/\s+/u)];
    return {
      name,
      env: { ...env, JOURNEY: name, JOURNEY_ARTIFACTS: join(out, name) },
      command: fundedByParent ? journey : [env.SEMIO_REPO_BINARY || "repo", "capacity", "run", `--memory=${memory}`, "--cpu=2", "--", ...journey],
    };
  });
}

async function main() {
  const args = process.argv.slice(2), here = import.meta.dir;
  const out = resolve(process.env.JOURNEY_OUTPUT || join(here, "🗑️generated", "all-journeys"));
  process.chdir(resolve(here, "../../../../../../.."));
  await mkdir(out, { recursive: true });
  const strict = ["refresh", "launch"].includes(process.env.SOURCING_ACTIVATION_ACTION || "");
  if (strict && (args.length || (process.env.LANGS || "en de") !== "en de")) {
    console.error("Strict acceptance requires the full English and German suite");
    return 2;
  }
  const summary = join(out, "summary.txt"), binding = join(out, "artifact-binding.json");
  await writeFile(summary, "", strict ? { flag: "wx" } : undefined);
  const env = { ...process.env };
  if (!args.length) delete env.STEPS;
  const runBinding = async (mode: string, path: string, suite?: string) => Bun.spawn([process.execPath, join(here, "functional-artifact-binding.ts"), mode, path, ...(suite ? [suite] : [])], { env, stdin: "ignore", stdout: "inherit", stderr: "inherit" }).exited;
  if (strict && await runBinding("init", binding) !== 0) return 1;
  let status = 0;
  const log = (line: string) => appendFile(summary, `${line}\n`);
  for (const run of planJourneys(args, env, here, out, process.execPath)) {
    const { name } = run;
    if (!roster.includes(name)) { console.error(`Unknown sourcing journey ${name}`); return 2; }
    if (strict) {
      if (await runBinding("check", binding) !== 0) { await log(`${name} boundary before failed`); status = 1; continue; }
      await log(`${name} boundary before passed`);
      const exists = await lstat(join(out, name, `${name}.json`)).then(() => true, error => { if (error.code === "ENOENT") return false; throw error; });
      if (exists) { await log(`${name} verdict already exists`); status = 1; continue; }
    }
    const fd = openSync(join(out, `${name}.txt`), "w");
    let result: number;
    try {
      try { result = await Bun.spawn(run.command, { env: run.env, stdin: "ignore", stdout: fd, stderr: fd }).exited; }
      catch (error) { writeSync(fd, `${error}\n`); result = 127; }
    } finally { closeSync(fd); }
    await log(`${name} exit ${result}`);
    if (result !== 0) status = 1;
    if (strict) {
      if (await runBinding("check", binding) !== 0) { await log(`${name} boundary after failed`); status = 1; }
      else await log(`${name} boundary after passed`);
      if (result === 0) {
        if (await runBinding("verdicts", join(out, name, `${name}.json`), name) !== 0) { await log(`${name} verdicts failed`); status = 1; }
        else await log(`${name} verdicts passed`);
      }
    }
  }
  return status;
}
if (import.meta.main) main().then(code => { process.exitCode = code; }).catch(error => { console.error(error); process.exitCode = 1; });
