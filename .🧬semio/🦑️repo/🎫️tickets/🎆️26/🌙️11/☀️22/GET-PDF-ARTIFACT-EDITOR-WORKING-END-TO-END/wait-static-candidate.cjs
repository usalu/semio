const { spawn } = require("node:child_process");
const { closeSync, existsSync, fstatSync, openSync, readSync } = require("node:fs");
const { join } = require("node:path");
const { setTimeout: delay } = require("node:timers/promises");
const { candidateBuildRun, candidateBuildId, candidateBuildInactive } = require("./candidate-build-run.cjs");

const [release, site, prefix, option] = process.argv.slice(2);
if (!/^[a-z][a-z0-9-]{0,40}$/u.test(release ?? "") || !/^[a-z][a-z0-9-]{0,14}$/u.test(site ?? "") ||
    !/^[a-z][a-z0-9-]{0,16}$/u.test(prefix ?? "") || (option && option !== "--plan")) {
  throw new Error("Usage: wait-static-candidate.cjs <capture name> <site name> <run prefix> [--plan]");
}
const generated = join(__dirname, "🗑️generated");
const log = join(generated, release + "-run.log");
const sitePath = join(generated, site);
const sealPath = join(generated, release + "-site-seal.json");
const plan = [
  ["boot", "startup", []],
  ["lg", "large", []],
  ["save", "save", []],
  ["exp", "compare-status,reconnect,previews,thumbnail,edges,a11y", ["lg", "save"]],
  ["sess", "firefox,cancel,tabs,stale,crash", ["lg", "save"]],
  ["forms", "forms,accessibility-fields,inherited-form,radio-unison,multiselect", ["exp"]],
  ["ext", "touch,removal", ["exp"]],
  ["files", "extraction,paced-export,svg-paced,print-frame,png-repeat,attachments,attachment-boundary,attachment-reference,annotations,comments-pagination", ["exp"]],
  ["pages", "page-organization,bookmark-expansion,merge-pages,find-replace,find-layer", ["exp"]],
  ["safety", "privacy,protected-open", ["sess"]],
  ["repeat", "repeat", ["sess", "forms", "ext"]],
];
const args = (name, gates) => ["tools", "exec", "--light", "bun", "--",
  join(__dirname, "run-static-acceptance.ts"), "--site", sitePath, "--site-seal", sealPath, "--run", prefix + "-" + name, "--gates", gates,
  ...(name === "repeat" ? ["--core-proof", join(generated, release + "-coreproof.json")] : [])];
if (option === "--plan") {
  console.log(JSON.stringify({ log, sitePath, jobs: plan.map(([name, gates, after]) => ({ name, after, args: args(name, gates) })) }, null, 2));
  process.exit(0);
}

const observeBuild = candidateBuildRun({ stateDirectory: process.env.SEMIO_MACHINE_STATE_DIRECTORY, log, release, site });
const running = new Set();
const states = new Map();
const inactive = candidateBuildInactive(performance.now(), 2 * 60 * 60 * 1000);
let stopping = false;
for (const signal of ["SIGINT", "SIGTERM"]) process.once(signal, () => {
  stopping = true;
  process.exitCode = signal === "SIGINT" ? 130 : 143;
  for (const child of running) child.kill(signal);
});

/** 📄️ Reads only the most recent bounded build output. */
function tail() {
  let descriptor;
  try { descriptor = openSync(log, "r"); }
  catch (error) { if (error.code === "ENOENT") return { text: "", size: 0 }; throw error; }
  try {
    const { size } = fstatSync(descriptor);
    const bytes = Buffer.alloc(Math.min(size, 64 * 1024));
    const header = Buffer.alloc(96);
    const id = candidateBuildId(header.toString("utf8", 0, readSync(descriptor, header, 0, header.length, 0)));
    const text = bytes.toString("utf8", 0, readSync(descriptor, bytes, 0, bytes.length, size - bytes.length));
    return { id, text, size };
  } finally {
    closeSync(descriptor);
  }
}

/** 🧪️ Runs an acceptance group after the build audit, with its own immutable evidence directory. */
function run(name, gates) {
  return new Promise(resolve => {
    if (stopping) return resolve(130);
    const descriptor = openSync(join(generated, prefix + "-" + name + "-live.log"), "a");
    const child = spawn("repo", args(name, gates), { stdio: ["ignore", descriptor, descriptor] });
    closeSync(descriptor);
    running.add(child);
    child.once("error", error => { console.error(name, error.message); running.delete(child); resolve(1); });
    child.once("exit", (code, signal) => {
      running.delete(child);
      console.log(name, code ?? signal);
      resolve(code ?? 1);
    });
  });
}

async function sealed() {
  if (!existsSync(sealPath)) return false;
  const { readStaticRelease } = await import("./static-release-authority.mjs");
  await readStaticRelease({
    site: sitePath,
    capture: join(generated, release + ".json"),
    proof: join(generated, release + "-coreproof.json"),
    seal: sealPath,
  });
  return true;
}

async function main() {
  for (const [name] of plan) if (existsSync(join(generated, prefix + "-" + name))) throw new Error("The run prefix has existing evidence: " + name);
  while (!stopping) {
    if (await sealed()) break;
    const build = observeBuild();
    if (build && build.exitCode !== null) {
      if (await sealed()) break;
      throw new Error("Candidate build " + build.id + " exited with code " + build.exitCode + " before its static seal was verified");
    }
    const output = tail();
    const exactActiveRun = build?.exitCode === null && build.id === output.id;
    if (/Release step (?:\S+ )?failed|without a successful capture|Cargo capture failed/u.test(output.text) || inactive(performance.now(), output.size, exactActiveRun)) {
      throw new Error("The exact candidate never passed its static audit");
    }
    await delay(4000);
  }
  if (stopping) return;
  for (const [name, gates, after] of plan) states.set(name, Promise.all(after.map(key => states.get(key))).then(() => run(name, gates)));
  const statuses = await Promise.all(states.values());
  if (!stopping) process.exitCode = statuses.every(code => code === 0) ? 0 : 1;
}
main().catch(error => { console.error(error.message); process.exitCode = 1; });
