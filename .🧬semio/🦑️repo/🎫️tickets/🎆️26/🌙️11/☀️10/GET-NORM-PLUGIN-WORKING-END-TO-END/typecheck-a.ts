#!/usr/bin/env bun
/**
 * 🔎️ Type check of the `repo` binary as it will be after group A: a fresh APFS copy of live in `~/typecheck-a`, the group `a` patches of `build-pause.ts`, then the install's own preflight check (`--locked --release --keep-going --lib --bins`) through `repo cargo`, compiling on this machine only.
 *
 * `bun <ticket>/typecheck-a.ts [--drop=<norm,…>] [--prepare-only|--check-only|--sync] [--start-by=HH:MM]` from anywhere. Live is only read. Log and error summary: `~/build-pause/typecheck-a.log`.
 */
import { spawn, spawnSync } from "node:child_process";
import { copyFileSync, createWriteStream, existsSync, mkdirSync, readFileSync, realpathSync, rmSync, statfsSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join, relative, resolve } from "node:path";
import { STEPS, patchTouches, perform, type Run } from "./build-pause";

const TICKET = import.meta.dir;
const LIVE = resolve(TICKET, "../../../../../../..");
const COPY = join(homedir(), "typecheck-a");
const LOGS = join(homedir(), "build-pause");
const LANE = "p871e8";
const MANIFEST = "🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📦️packages/🦀️rust/Cargo.toml";
const CHECK = ["capacity", "run", "--memory=3000", "--cpu=2", "--", "repo", "cargo", "--store=shared", "--configuration=release", "--parallelism=2", "--language=en", "--", "check", "--locked", "--release", "--keep-going", "--lib", "--bins", "--manifest-path", join(COPY, MANIFEST)];
const LOCKED = ["cargo", "--store=shared", "--configuration=release", "--parallelism=1", "--language=en", "--", "metadata", "--offline", "--locked", "--format-version", "1", "--manifest-path", join(COPY, MANIFEST)];
const QUIET = { SEMIO_OFFLOAD: "never", SEMIO_REMOTE_CACHE_UPLOAD: "false", SEMIO_FLEET_FETCH: "off" };
const CLONE = `
import ctypes, importlib.util, os, sys
spec = importlib.util.spec_from_file_location("frozen", sys.argv[1]); frozen = importlib.util.module_from_spec(spec); spec.loader.exec_module(frozen)
clone = ctypes.CDLL(None, use_errno=True).clonefile
names = frozen.listed()
for name in names:
    source, target = os.path.join(frozen.LIVE, name), os.path.join(sys.argv[2], name)
    os.makedirs(os.path.dirname(target), exist_ok=True)
    if os.path.islink(source) and os.path.isabs(os.readlink(source)): sys.exit("refused: absolute link " + name)
    if clone(source.encode(), target.encode(), 1) != 0 and os.path.lexists(source): sys.exit("refused: clone failed for " + name)
print(len(names))
`;
const SYNC = `
import filecmp, importlib.util, os, shutil, sys
spec = importlib.util.spec_from_file_location("frozen", sys.argv[1]); frozen = importlib.util.module_from_spec(spec); spec.loader.exec_module(frozen)
patched, changed = set(sys.argv[3].split("\\n")), 0
for name in frozen.listed():
    source, target = os.path.join(frozen.LIVE, name), os.path.join(sys.argv[2], name)
    if name in patched or os.path.islink(source) or os.path.isfile(target) and filecmp.cmp(source, target, shallow=False): continue
    os.makedirs(os.path.dirname(target), exist_ok=True); shutil.copyfile(source, target); changed += 1
print(changed)
`;

/** 🧾️ The files `rustc` names for its errors, with each file's distinct error heads. */
export function errors(log: string): Map<string, Set<string>> {
  const found = new Map<string, Set<string>>();
  let head = "";
  for (const line of log.replace(/\u001b\[[0-9;]*m/g, "").split("\n")) {
    if (/^(error|warning)\b/.test(line)) head = line.startsWith("error") ? line : "";
    const at = head && /^\s*--> (.+?):\d+:\d+/.exec(line);
    if (!at) continue;
    const file = at[1]!.replace(`${COPY}/`, "");
    found.set(file, (found.get(file) ?? new Set()).add(head));
    head = "";
  }
  return found;
}

const TSC = { noEmit: true, skipLibCheck: true, strict: true, target: "esnext", module: "esnext", moduleResolution: "bundler", allowImportingTsExtensions: true, resolveJsonModule: true, types: ["bun", "node"] };

/** 🟦️ `tsc` over `files` of the tree `root`, packages and types read from `modules`; each error once, without its position, so two trees compare. Writes only the configuration into `scratch`. */
export function typeErrors(root: string, files: readonly string[], modules: string, scratch: string): Set<string> {
  mkdirSync(scratch, { recursive: true });
  const config = join(scratch, "tsconfig.json");
  const real = realpathSync(root);
  const held = files.map((file) => join(real, file)).filter((file) => existsSync(file));
  writeFileSync(config, JSON.stringify({ compilerOptions: { ...TSC, typeRoots: [join(modules, "@types")], paths: { "*": [join(modules, "*"), join(modules, "@types/*")] } }, files: held }));
  const booked = process.env.SEMIO_HOST_CAPACITY_GRANT ? [] : ["repo", "--language=en", "capacity", "run", "--memory=1700", "--"];
  const [tool, ...argv] = [...booked, process.execPath, join(modules, "typescript/bin/tsc"), "-p", config, "--pretty", "false"];
  const ran = spawnSync(tool!, argv, { cwd: real, encoding: "utf8", maxBuffer: 1 << 28 });
  if (ran.status === null || (ran.status !== 0 && !/error TS\d+/.test(ran.stdout))) throw new Error(`tsc did not run (status ${ran.status}, signal ${ran.signal}): ${ran.stdout}${ran.stderr}`);
  return new Set(ran.stdout.split("\n").flatMap((line) => {
    const found = /^(.+?)\(\d+,\d+\): (error TS\d+: .*)$/.exec(line);
    return found ? [`${relative(real, resolve(real, found[1]!))} ${found[2]!.replaceAll(real, "")}`] : [];
  }));
}

function owner(file: string): string {
  const steps = STEPS.filter((step) => step.group === "a" && step.kind === "patch" && existsSync(join(TICKET, step.file)) && patchTouches(join(TICKET, step.file)).includes(file));
  if (steps.length) return `patched by ${steps.map((step) => `${step.id} (${step.owner})`).join(", ")}`;
  const last = spawnSync("git", ["--no-optional-locks", "-C", LIVE, "log", "-1", "--format=%h %an %ad", "--date=short", "--", file], { encoding: "utf8" }).stdout.trim();
  const dirty = spawnSync("git", ["--no-optional-locks", "-C", LIVE, "status", "--porcelain", "--", file], { encoding: "utf8" }).stdout.trim();
  return `not in our patches; last commit ${last || "none"}${dirty ? "; changed in live since" : ""}`;
}

async function main(argv: string[]): Promise<number> {
  for (const norm of argv.filter((arg) => arg.startsWith("--drop=")).flatMap((arg) => arg.slice(7).split(","))) {
    const dropped = spawnSync(process.execPath, [join(TICKET, "lane-drop-norm.ts"), LANE, norm, "--go"], { cwd: LIVE, stdio: "inherit" });
    if (dropped.status !== 0) return 1;
  }
  const lane = join(LIVE, ".cache/b/r/m/u/l", LANE);
  const free = existsSync(lane) ? statfsSync(lane).bavail * statfsSync(lane).bsize / 2 ** 30 : 0;
  console.log(`lane ${LANE}: ${free.toFixed(1)} GiB free`);
  if (free < 3 && !argv.includes("--prepare-only")) return console.log("REFUSED  less than 3 GiB free in the lane; name finished norms with --drop=") ?? 1;
  const sync = argv.includes("--sync"), reuse = sync || argv.includes("--check-only");
  if (!reuse) rmSync(COPY, { recursive: true, force: true });
  mkdirSync(COPY, { recursive: true });
  const cloned = reuse ? { status: 0, stdout: "reused, no", stderr: "" } : spawnSync("/usr/bin/python3", ["-I", "-B", "-c", CLONE, join(TICKET, "norm-frozen-sync.py"), COPY], { encoding: "utf8" });
  if (cloned.status !== 0) return console.log(`REFUSED  copy: ${cloned.stderr.slice(-600)}`) ?? 1;
  console.log(`copy: ${cloned.stdout.trim()} files in ${COPY}`);
  mkdirSync(LOGS, { recursive: true });
  const run: Run = { root: COPY, go: true, scratch: join(LOGS, "typecheck-a-undo"), slots: {} };
  rmSync(run.scratch, { recursive: true, force: true });
  mkdirSync(run.scratch, { recursive: true });
  const patches = STEPS.filter((step) => step.group === "a" && !step.phase && step.kind === "patch");
  const patched = [...new Set(patches.flatMap((step) => (step.kind === "patch" && existsSync(join(TICKET, step.file)) ? patchTouches(join(TICKET, step.file)) : [])))];
  if (sync) {
    run.root = join(LOGS, "typecheck-a-sync");
    rmSync(run.root, { recursive: true, force: true });
    for (const file of patched) if (existsSync(join(LIVE, file))) { mkdirSync(dirname(join(run.root, file)), { recursive: true }); copyFileSync(join(LIVE, file), join(run.root, file)); }
    const synced = spawnSync("/usr/bin/python3", ["-I", "-B", "-c", SYNC, join(TICKET, "norm-frozen-sync.py"), COPY, patched.join("\n")], { encoding: "utf8" });
    if (synced.status !== 0) return console.log(`REFUSED  sync: ${synced.stderr.slice(-600)}`) ?? 1;
    console.log(`sync: ${synced.stdout.trim()} unpatched files rewritten`);
  }
  const done = new Set<string>();
  for (const step of reuse && !sync ? [] : patches) {
    const result = perform(step, run, done);
    console.log(`${result.state.padEnd(8)} ${step.id} ${result.detail}`);
    if (result.state !== "ok") return 1;
    done.add(step.id);
  }
  if (sync) {
    const differs = patched.filter((file) => existsSync(join(run.root, file)) && !(existsSync(join(COPY, file)) && readFileSync(join(COPY, file)).equals(readFileSync(join(run.root, file)))));
    for (const file of differs) { mkdirSync(dirname(join(COPY, file)), { recursive: true }); copyFileSync(join(run.root, file), join(COPY, file)); }
    console.log(`sync: ${differs.length} patched files rewritten`);
    rmSync(run.root, { recursive: true, force: true });
  }
  const locked = spawnSync("repo", LOCKED, { cwd: LIVE, encoding: "utf8", env: { ...process.env, ...QUIET }, maxBuffer: 1 << 30 });
  if (locked.status !== 0) return console.log(`REFUSED  the lock does not fit the copy:\n${locked.stderr.slice(-600)}`) ?? 1;
  console.log("lock: fits the copy");
  if (argv.includes("--prepare-only")) return 0;
  const scripts = patched.filter((file) => /\.tsx?$/.test(file));
  const [after, before] = [COPY, LIVE].map((root, index) => typeErrors(root, scripts, join(LIVE, "node_modules"), join(LOGS, `typecheck-a-tsc-${index}`)));
  const fresh = [...after!].filter((error) => scripts.some((file) => error.startsWith(`${file} `)) && !before!.has(error));
  console.log(`TypeScript: ${scripts.length} patched files, ${fresh.length} new errors${fresh.map((error) => `\n  ${error}`).join("")}`);
  const path = join(LOGS, "typecheck-a.log");
  const log = createWriteStream(path);
  let text = "";
  const status = await new Promise<number>((settle) => {
    const child = spawn("repo", CHECK, { cwd: LIVE, detached: true, env: { ...process.env, ...QUIET } });
    const began = Date.now();
    let stopped = "";
    const stop = (reason: string) => { if (stopped) return; stopped = reason; console.log(`STOP  ${reason}`); child.kill("SIGTERM"); };
    const by = argv.find((arg) => arg.startsWith("--start-by="))?.slice(11).split(":").map(Number);
    const deadline = by ? new Date().setHours(by[0]!, by[1]!, 0, 0) : Infinity;
    const watch = setInterval(() => {
      const volume = statfsSync(lane), used = (volume.blocks - volume.bfree) * volume.bsize / 2 ** 30;
      const foreign = /building in lane (?!p871e8)(\w+)/.exec(text);
      if (used >= 13) stop(`lane ${LANE} holds ${used.toFixed(1)} GiB`);
      else if (Date.now() - began >= 40 * 60_000) stop("40 minutes reached");
      else if (Date.now() >= deadline && !/^\s*(Checking|Compiling) /m.test(text.replace(/\u001b\[[0-9;]*m/g, ""))) stop(`not compiling by ${by!.join(":")}`);
      else if (foreign) stop(`cargo builds in lane ${foreign[1]}, not ${LANE}`);
    }, 5_000);
    for (const stream of [child.stdout, child.stderr]) stream.on("data", (chunk: Buffer) => { process.stdout.write(chunk); log.write(chunk); text += chunk; });
    child.on("close", (code) => { clearInterval(watch); settle(stopped ? 75 : code ?? 1); });
  });
  const summary = [...errors(text)].map(([file, heads]) => `${file}\n  ${owner(file)}\n  ${[...heads].join("\n  ")}`).join("\n");
  log.end(`\n## exit ${status}\n${summary}\n`);
  console.log(`exit ${status}; log ${path}\n${summary}`);
  return status || (fresh.length ? 1 : 0);
}

if (import.meta.main) process.exit(await main(process.argv.slice(2)));
