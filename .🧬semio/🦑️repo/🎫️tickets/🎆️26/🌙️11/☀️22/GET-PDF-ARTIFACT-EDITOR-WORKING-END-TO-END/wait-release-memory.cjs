const { spawn, spawnSync } = require("node:child_process");
const { existsSync } = require("node:fs");
const { join } = require("node:path");
const { setTimeout: delay } = require("node:timers/promises");
const { releaseDiskReady } = require("./release-disk.cjs");

const [name, site, option, reported] = process.argv.slice(2);
const carrier = option === "--poc-carrier" || option === "--plan-poc-carrier";
const full = option === "--poc-full" || option === "--plan-poc-full";
const lean = carrier || full || option === "--poc-lean" || option === "--plan-poc-lean";
const poc = lean || option === "--poc" || option === "--plan-poc";
if (!/^[a-z][a-z0-9-]{0,40}$/u.test(name ?? "") || !/^[a-z][a-z0-9-]{0,14}$/u.test(site ?? "") ||
    (option === undefined ? process.argv.length !== 4 : ["--poc", "--poc-lean", "--poc-full", "--poc-carrier"].includes(option) ? process.argv.length !== 5 :
      !["--plan", "--plan-poc", "--plan-poc-lean", "--plan-poc-full", "--plan-poc-carrier"].includes(option) || !/^\d+$/u.test(reported ?? "") ||
      !Number.isSafeInteger(Number(reported)) || process.argv.length !== 6)) {
  throw Error("Usage: wait-release-memory.cjs <capture name> <site name> [--poc | --poc-lean | --poc-full | --poc-carrier | --plan <reachable MiB> | --plan-poc <reachable MiB> | --plan-poc-lean <reachable MiB> | --plan-poc-full <reachable MiB> | --plan-poc-carrier <reachable MiB>]");
}
const pocGrants = [2560, 2304, 1792];
const configuredCap = process.env.PDF_RELEASE_PARENT_CAP;
const configuredMin = process.env.PDF_RELEASE_PARENT_MIN;
for (const bound of [configuredMin, configuredCap]) {
  if (bound !== undefined && (!["--poc-lean", "--plan-poc-lean"].includes(option) ||
      !pocGrants.some(grant => String(grant) === bound))) {
    throw Error("Lean PDF release parent bounds must be 1792, 2304 or 2560 MiB");
  }
}
const parentMin = configuredMin === undefined ? 0 : Number(configuredMin);
const parentCap = configuredCap === undefined ? Infinity : Number(configuredCap);
if (parentMin > parentCap) throw Error("Lean PDF release parent minimum is above the cap");
const grants = carrier ? [4096, 2560] : full ? [6144, 5632] : poc ? pocGrants : [6144, 5120];
const selected = reachable => grants.find(grant => parentMin <= grant && grant <= parentCap && grant <= reachable) ?? null;
if (option === "--plan" || option === "--plan-poc" || option === "--plan-poc-lean" || option === "--plan-poc-full" || option === "--plan-poc-carrier") {
  console.log(JSON.stringify({carriedMiB: selected(Number(reported))}));
  process.exit(0);
}
const generated = join(__dirname, "🗑️generated");
if (existsSync(join(generated, name + ".json")) || existsSync(join(generated, site))) {
  throw Error("The future release needs an unused capture and site name");
}

const stop = new AbortController();
let child;
for (const signal of ["SIGINT", "SIGTERM"]) process.once(signal, () => {
  stop.abort();
  child?.kill(signal);
});

function capacity() {
  const result = spawnSync("repo", ["capacity", "status", "--json"], { encoding: "utf8", timeout: 10000 });
  if (result.status !== 0 || !result.stdout) return null;
  try {
    const report = JSON.parse(result.stdout);
    return Number.isSafeInteger(report.evaluation?.reachableMegabytes) ? report : null;
  } catch {
    return null;
  }
}

async function main() {
  while (!stop.signal.aborted) {
    const { evaluation, disk } = capacity() ?? {};
    const reachable = configuredMin === undefined ? evaluation?.reachableMegabytes :
      Math.min(evaluation?.reachableMegabytes, evaluation?.headroomMegabytes);
    const carried = selected(reachable);
    if (carried !== null && releaseDiskReady(disk)) {
      const snapshot = spawnSync("repo", ["tools", "exec", "--light", "bun", "--", join(__dirname, "pdf-owner-graph-check.mjs"),
        "--snapshot-v2", name + "-owner-live-pre.json"], {stdio: "inherit", timeout: 10000});
      if (snapshot.status !== 0) throw snapshot.error ?? Error("The live PDF owner graph could not be recorded");
      if (stop.signal.aborted) break;
      console.log("Submitting the exact release through normal host admission with", carried, "MiB carried");
      const args = ["tools", "exec", "--light", "node", "--", join(__dirname, "build-current-release.cjs"),
        name, site, "--compiler-memory=" + carried];
      const env = poc ? { ...process.env, PDF_COMPONENT_FINAL_LTO: "off", PDF_SNAPSHOT_CODEGEN_UNITS: "32",
        PDF_COMPONENT_CODEGEN_UNITS: "32", PDF_COMPONENT_LINK_MAP: "0" } : process.env;
      child = lean
        ? spawn(process.execPath, [join(__dirname, "build-poc-release-lean.cjs"), name, site, String(carried)], { stdio: "inherit", env })
        : spawn("repo", args, { stdio: "inherit", env });
      process.exitCode = await new Promise((resolve, reject) => {
        child.once("error", reject);
        child.once("exit", (code, signal) => resolve(code ?? (signal === "SIGINT" ? 130 : 143)));
      });
      return;
    }
    console.log("Waiting to submit the release", JSON.stringify({
      reachableMiB: evaluation?.reachableMegabytes ?? null, readyNowMiB: evaluation?.headroomMegabytes ?? null,
      diskLevel: disk?.level ?? null, diskFreeBytes: disk?.volume?.freeBytes ?? null,
    }));
    try { await delay(30000, undefined, {signal: stop.signal}); }
    catch (error) { if (!stop.signal.aborted) throw error; }
  }
  process.exitCode = 130;
}
main().catch(error => { console.error(error.message); process.exitCode = 1; });
