import { createHash, randomUUID } from "node:crypto";
import { mkdirSync, readFileSync, realpathSync, rmSync } from "node:fs";
import { homedir, userInfo } from "node:os";
import { dirname, join } from "node:path";
import { spawnSync } from "node:child_process";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";

const root = realpathSync(process.cwd()), home = homedir(), user = userInfo();
const base = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules");
const worker = join(base, "🤝️shared-worktree/👷️worker-status");
const script = join(worker, "📜️script.ts");
const mac = await import(pathToFileURL(join(worker, "🍎️macos/🟦️.ts")).href);
const service = await import(pathToFileURL(join(worker, "🟨️status.mjs")).href);
const topology = await import(pathToFileURL(join(base, "🤝️shared-worktree/🗺️topology/🟦️.ts")).href);
const readiness = await import(pathToFileURL(join(base, "📚️library/🏗️build/🏡️resident/🔐️consent/🏠️host/🚦️readiness/🟦️.ts")).href);
const signing = await import(pathToFileURL(join(base, "📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🟨️.mjs")).href);
const fail = (message: string): never => { throw Error(message); };
const digest = (data: string | Buffer) => createHash("sha256").update(data).digest("hex");
const output = (out: ReturnType<typeof spawnSync>) => ({ status: out.status ?? 1, stdout: String(out.stdout ?? ""), stderr: String(out.stderr ?? out.error ?? "") });
type Result = {status: number; stdout: string; stderr: string};
type Run = (command: string, args: readonly string[], extra?: Readonly<Record<string, string>>) => Result;
type Proof = (program: string) => Result;
const viabilityRunner = (run: Run, candidates: readonly string[], proof: Proof): Run => (command, args, extra) => {
  const version = run(command, args, extra);
  if (args.length !== 1 || args[0] !== "--version" || !candidates.includes(command) || version.status !== 0) return version;
  const actual = proof(command);
  return actual.status === 0 ? version : { status: actual.status, stdout: "", stderr: `worker-status life probe failed: ${actual.stderr}` };
};
const args = process.argv.slice(2);
if (args.length === 1 && args[0] === "--self-test") {
  const candidates = ["old", "working"], calls: string[] = [];
  const fake: Run = (program) => { calls.push(`version:${program}`); return { status: 0, stdout: "version", stderr: "" }; };
  const proof: Proof = program => { calls.push(`life:${program}`); return { status: program === "old" ? 1 : 0, stdout: "", stderr: "failure" }; };
  const result = mac.pickWorkerStatusProgramV1(viabilityRunner(fake, candidates, proof), candidates);
  if (!("program" in result) || result.program !== "working" || calls.join(",") !== "version:old,life:old,version:working,life:working") fail("Failed launcher selection test");
  const none = mac.pickWorkerStatusProgramV1(viabilityRunner(fake, candidates, () => ({ status: 1, stdout: "", stderr: "failure" })), candidates);
  if (!("error" in none)) fail("Failed all-candidates-refused test");
  const definition = mac.renderWorkerStatusAgentV1(topology.readTopologyV1(), "g1", { home: "/Users/test", user: "test", worktree: "/Users/test/Documents/semio", language: "en" });
  const life = mac.workerStatusLifeAgentV1(mac.withWorkerStatusProgramV1(definition, "/Users/test/.local/bin/repo"), "/tmp/probe.json");
  if (!life || !life.includes("SemioFleetHost") || !life.includes("/Users/test/.local/bin/repo") || !life.includes("<string>life</string><string>/tmp/probe.json</string>") || life.includes("<string>serve</string>")) fail("Failed signed-host life definition test");
  console.log(JSON.stringify({ tests: 3, result: "passed" }));
  process.exit(0);
}
if (!(args.length === 1 && args[0] === "--dry-run") && !(args.length === 2 && args[0] === "--apply" && /^[a-f0-9]{64}$/.test(args[1]))) fail("Use --self-test, --dry-run or --apply <preview-digest>");
const machinePath = join(root, ".cache/f/machine.json"), syncPath = join(root, ".cache/f/sync.json");
const guard = () => {
  const machine = JSON.parse(readFileSync(machinePath, "utf8")), sync = JSON.parse(readFileSync(syncPath, "utf8"));
  if (process.platform !== "darwin" || machine.originId !== "g1-m12" || machine.groupId !== "g1" || sync.version !== 1 || sync.enabled !== false || sync.intent !== "deliberate") fail("Expected g1-m12 with deliberate sync-off");
};
guard();
const environment = { ...process.env, HOME: home, SEMIO_WORKSPACE_ROOT: root, SEMIO_LANGUAGE: "en" };
const directory = service.workerStatusDirectoryV1(environment), socket = service.workerStatusSocketV1(environment);
const target = join(home, "Library/LaunchAgents/tech.semio.fleet.worker-status.plist");
const host = join(home, "Library/Application Support/semio/fleet/host/SemioFleetHost.app/Contents/MacOS/SemioFleetHost");
const prior = (() => { try { return readFileSync(target); } catch { return Buffer.alloc(0); } })();
const command: Run = (program, argv, extra) => output(spawnSync(program, [...argv], { encoding: "utf8", timeout: 30000, cwd: worker, env: { ...environment, ...extra } }));
const check = command("/usr/bin/codesign", ["--verify", "--strict", host]);
const details = command("/usr/bin/codesign", ["-dv", host]);
if (check.status !== 0 || !details.stderr.includes("Identifier=tech.semio.fleet.host")) fail("Signed fleet host is missing or has the wrong identity");
if (command("/bin/launchctl", ["print", `gui/${user.uid}`]).status !== 0) fail("The graphical launchd domain is unavailable");
const candidates: string[] = [...mac.workerStatusProgramsV1(home)];
const probeRoot = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated", `worker-program-probe-${process.pid}`);
const proof: Proof = program => {
  const life = join(probeRoot, "life"), marker = join(life, `${randomUUID()}.json`);
  mkdirSync(life, { recursive: true, mode: 0o700 });
  try {
    const result = command(program, [script, "life", marker], { SEMIO_WORKER_STATUS_DIR: probeRoot });
    if (result.status !== 0) return result;
    const record = JSON.parse(readFileSync(marker, "utf8"));
    if (record.version !== 1 || !Number.isInteger(record.pid) || record.pid <= 0 || record.implementation !== service.workerStatusImplementationV1()) return { status: 1, stdout: "", stderr: "invalid life marker" };
    return { status: 0, stdout: "", stderr: "" };
  } catch (error) { return { status: 1, stdout: "", stderr: String(error) }; }
  finally { rmSync(marker, { force: true }); rmSync(`${marker}.next`, { force: true }); }
};
const runner = viabilityRunner(command, candidates, proof);
const attempts: {program: string; status: number; reason: string}[] = [];
const recording: Run = (program, argv, extra) => { const result = runner(program, argv, extra); if (argv.length === 1 && argv[0] === "--version" && candidates.includes(program)) attempts.push({ program, status: result.status, reason: result.stderr.trim().split("\n")[0].slice(0, 240) }); return result; };
let chosen;
try { chosen = mac.pickWorkerStatusProgramV1(recording, candidates); }
finally { rmSync(probeRoot, { recursive: true, force: true }); }
if (!("program" in chosen)) fail(`No candidate can execute the worker-status life command: ${chosen.error}`);
const rendered = mac.renderWorkerStatusAgentV1(topology.readTopologyV1(), "g1", { home, user: user.username, worktree: root, language: "en" });
if (mac.workerStatusHostPreflightV1(rendered) !== "ready") fail("The signed host is not first in the rendered definition");
const desired = mac.withWorkerStatusProgramV1(rendered, chosen.program);
const resolved = realpathSync(chosen.program), programHash = digest(readFileSync(resolved)), hostHash = digest(readFileSync(host)), scriptHash = digest(readFileSync(script));
const reviewed = digest(JSON.stringify({ target, prior: digest(prior), desired, host: hostHash, program: chosen.program, resolved, executable: programHash, script: scriptHash }));
if (args[0] === "--dry-run") {
  console.log(JSON.stringify({ origin: "g1-m12", target, host, attempts, chosen: chosen.program, desired, digest: reviewed, sync: "deliberate-off" }, null, 2));
  process.exit(0);
}
if (args[1] !== reviewed) fail("The current plan does not match the reviewed preview digest");
guard();
const guardPlan = () => {
  guard();
  if (digest((() => { try { return readFileSync(target); } catch { return Buffer.alloc(0); } })()) !== digest(prior)) fail("The installed agent changed after preview");
  if (realpathSync(chosen.program) !== resolved || digest(readFileSync(resolved)) !== programHash || digest(readFileSync(host)) !== hostHash || digest(readFileSync(script)) !== scriptHash) fail("A reviewed executable or script changed");
};
guardPlan();
const liveRun: Run = (program, argv, extra) => {
  if (argv.length === 1 && argv[0] === "--version" && candidates.includes(program)) {
    if (program !== chosen.program) return { status: 1, stdout: "", stderr: "not the reviewed program" };
    guardPlan();
    try { return recording(program, argv, extra); } finally { rmSync(probeRoot, { recursive: true, force: true }); }
  }
  return command(program, argv, extra);
};
let mutationBegun = false;
const ports = {
  uid: user.uid, user: user.username, home, directory,
  run: liveRun,
  identity: async (signal?: AbortSignal) => { try { const [answer] = await service.workerStatusRequestV1(socket, { op: "identity" }, { timeoutMs: 1500, signal }); return answer?.ok === true ? answer.value : undefined; } catch { return undefined; } },
  probe: async () => { try { const [answer] = await service.workerStatusRequestV1(socket, { op: "identity" }, { timeoutMs: 1500 }); return JSON.stringify(answer); } catch (error) { return String(error); } },
  drain: async () => { if (!mutationBegun) { guardPlan(); mutationBegun = true; } try { const [answer] = await service.workerStatusRequestV1(socket, { op: "drain" }, { timeoutMs: 1500 }); return answer?.ok === true; } catch { return false; } },
  sign: (bundle: string) => signing.signStableIdentityV1(bundle, { kind: "status", home }),
  sleep: (milliseconds: number, signal?: AbortSignal) => sleep(milliseconds, undefined, { signal }),
  hostState: () => readiness.hostReadinessV1({ home, environment, root }),
  progress: (notice: {en: string; de: string}) => console.error(`${notice.en} / ${notice.de}`),
};
const result = await mac.installWorkerStatusV1(ports, rendered, "en");
console.log(JSON.stringify(result, null, 2));
if (!["installed", "unchanged"].includes(result.action)) process.exitCode = 1;
