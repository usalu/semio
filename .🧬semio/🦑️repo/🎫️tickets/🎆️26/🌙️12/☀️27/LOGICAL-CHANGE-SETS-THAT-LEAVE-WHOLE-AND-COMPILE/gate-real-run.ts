/** 🛎️ One answer of a compile check on a real worker for a change set that lies in no file: two files of one small leaf crate, held in memory.
 * `--case=good` adds a harmless private module and the `mod` line that names it, `--case=broken` the same with a type error in the new file, `--case=names` the `mod` line alone, which the closure of the edits must find without a worker.
 * `--way=carried` (default) sends the folder of the crate with the changed bytes through `cargo carried` (one compiler); `--way=gate` asks the compile gate of change sets with the real ports of the staged text.
 * `--prepare` picks the crate, finds the closed set and lays the folder (slow, no worker); `--upload` puts the folder of each case into the content store (no worker) and keeps its digest, so that `--send` starts at once; `--plan` only plans the gate; `--dry` runs up to the scheduler or through a stood-in one and sends nothing; `--send` hands ONE job to the named worker: never this machine, no second attempt, at most 15 minutes, then the job is cancelled at the scheduler and on the worker. `broken` is sent only after `good` has ended.
 * The report goes to `🗑️generated/gate-real-<case>.json` (`-<mode>` for everything but `--send` and `names`). Exit 0: the expected answer, 1: another answer, 4: no worker, 5: ended by the time limit or a signal.
 *
 * usage: repo tools exec bun -- gate-real-run.ts --worker=<name> --case=<good|broken|names> (--prepare|--upload|--plan|--dry|--send) [--way=carried|gate] [--crate=<name>] [--given=<crate as JSON: name, directory, workspace, dependents, dependencies, compiled; skips the slow Rust graph>]
 * @see ./gate-real-run-2026-12-31.md */
import { createHash } from "node:crypto";
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { dirname, join, posix, resolve } from "node:path";

const root = resolve(import.meta.dir, "../../../../../../.."), stage = join(homedir(), ".local/share/semio/set-gate-3-stage");
const started = Date.now(), args = process.argv.slice(2);
const argument = (name: string): string | undefined => args.find((word) => word.startsWith(`--${name}=`))?.slice(name.length + 3);
const worker = argument("worker"), kind = argument("case") as "good" | "broken" | "names", way = argument("way") ?? "carried", mode = ["prepare", "upload", "plan", "dry", "send"].filter((name) => args.includes("--" + name));
if (!["good", "broken", "names"].includes(kind) || (kind !== "names" && (!worker || mode.length !== 1)) || !["carried", "gate"].includes(way)) {
  process.stderr.write("usage: --worker=<name> --case=<good|broken|names> (--prepare|--upload|--plan|--dry|--send) [--way=carried|gate] [--crate=<name>]\n");
  process.exit(2);
}
const send = mode[0] === "send", dry = mode[0] === "dry", folder = join(homedir(), ".local/share/semio/gate-real-folder"), generated = join(import.meta.dir, "🗑️generated"), runSeconds = 900, startSeconds = 120;
const preparedFile = join(generated, "gate-real-prepared.json"), reportName = (name: string): string => join(generated, `gate-real-${name}${name === "names" || send ? "" : "-" + way + "-" + mode[0]}.json`);

const staged = new Map<string, string>(Object.keys(JSON.parse(readFileSync(join(stage, "stage.json"), "utf8")).bases)
  .filter((path) => path.endsWith(".ts") && !path.includes("🧪️tests") && existsSync(join(root, path)) && !readFileSync(join(root, path)).equals(readFileSync(join(stage, "tree", path))))
  .map((path) => [join(root, path), join(stage, "tree", path)]));
const substituted = new Set<string>();
if (staged.size) Bun.plugin({ name: "staged-gate", setup(build) {
  build.onLoad({ filter: new RegExp("^(" + [...staged.keys()].map((path) => path.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")).join("|") + ")$") }, (loaded) => {
    substituted.add(loaded.path.slice(root.length + 1));
    return { contents: readFileSync(staged.get(loaded.path)!, "utf8"), loader: "ts" };
  });
} });

const M = "🧰️framework/🛍️products/🦑️repo/🔨️modules", B = `${M}/📚️library/🏗️build`, CG = `${M}/🤝️shared-worktree/🧩️change-group`, CT = `${B}/🌐️remote-execution/🚀️offload/🔬️checkout-test`;
const load = (path: string): Promise<any> => import(join(root, path));
const RO = `${B}/🌐️remote-execution/🚀️offload/🛰️remote-operation`;
const gate = await load(`${CG}/🚦️gate/🟦️.ts`), fleet = await load(`${CG}/🚦️gate/🛰️fleet/🟦️.ts`), closure = await load(`${CG}/🧳️closure/🟦️.ts`);
const rust = await load(`${B}/🦀️rust-change/🟦️.ts`), adapters = await load(`${M}/🤝️shared-worktree/🧩️missing-half/🔌️adapters/🟦️.ts`);
const client = await load(`${CT}/🔌️client/🟦️.ts`), policyOf = await load(`${CT}/📐️policy/🟦️.ts`);

const events: unknown[] = [], report: Record<string, unknown> = { case: kind, way, mode: mode[0] ?? "names", worker };
const note = (event: Record<string, unknown>): void => {
  const row = { atMs: Date.now() - started, at: new Date().toISOString(), ...event };
  events.push(row);
  process.stdout.write(JSON.stringify(row) + "\n");
};
const finish = (code: number): never => {
  Object.assign(report, { events, substituted: [...substituted], seconds: (Date.now() - started) / 1000, maxResidentRaw: process.resourceUsage().maxRSS });
  mkdirSync(generated, { recursive: true });
  const out = reportName(kind);
  writeFileSync(out, JSON.stringify(report, null, 1));
  process.stdout.write(`${out}\nseconds ${report.seconds} maxRSS ${report.maxResidentRaw}\n`);
  process.exit(code);
};

const given = argument("given");
const prepared = given ? { crate: JSON.parse(given) } : mode[0] !== "prepare" && !argument("crate") && (send || existsSync(preparedFile)) ? JSON.parse(readFileSync(preparedFile, "utf8")) : undefined;
const graphStarted = Date.now(), graph = prepared && way === "carried" ? undefined : rust.rustGraphV1(root);
const dependencies = (name: string): Set<string> => {
  const seen = new Set([name]), todo = [name];
  while (todo.length) for (const next of graph.dependencies.get(todo.pop()!) ?? []) if (!seen.has(next)) { seen.add(next); todo.push(next); }
  return seen;
};
const counted = (name: string) => {
  const dependents: string[] = rust.rustDirectDependentsV1(graph, name), union = new Set<string>();
  for (const crate of [name, ...dependents]) for (const other of dependencies(crate)) union.add(other);
  return { name, directory: graph.directories.get(name) as string, workspace: graph.workspaces.get(name) as string, dependencies: dependencies(name).size - 1, dependents, compiled: union.size };
};
const rootOf = (directory: string): string | undefined => {
  const manifest = readFileSync(join(root, directory, "Cargo.toml"), "utf8"), declared = /\[lib\][^[]*?\npath\s*=\s*"([^"]+)"/.exec(manifest)?.[1], path = posix.join(directory, declared ?? "src/lib.rs");
  return existsSync(join(root, path)) ? path : undefined;
};
const smallest = () => [...graph.directories.keys()].map(counted)
  .filter((row) => row.dependents.length >= 1 && row.dependents.length <= 5 && rootOf(row.directory) && existsSync(join(root, posix.dirname(row.workspace), "Cargo.lock")) && row.dependents.every((other) => graph.workspaces.get(other) === row.workspace))
  .sort((a, b) => a.compiled - b.compiled || (a.name < b.name ? -1 : 1))[0]!;
const pick = prepared && way === "carried" ? prepared.crate : argument("crate") ? counted(argument("crate")!) : prepared ? counted(prepared.crate.name) : smallest();
report.crate = pick;
note({ stage: "crate", ...pick, crates: graph?.directories.size, graphMs: Date.now() - graphStarted });

const lib = rootOf(pick.directory)!, probe = posix.join(posix.dirname(lib), "🩺️gate-probe.rs"), before = readFileSync(join(root, lib), "utf8");
const bytes = new Map<string, Uint8Array>([[lib, new TextEncoder().encode(`${before}${before.endsWith("\n") ? "" : "\n"}\n#[path = "🩺️gate-probe.rs"]\nmod gate_probe;\n`)]]);
if (kind !== "names") bytes.set(probe, new TextEncoder().encode(`//! 🩺️ A private module the compile gate is asked about; it is never written.\n#[allow(dead_code)]\npub(crate) fn gate_probe() -> u32 {\n    ${kind === "broken" ? '"not a number"' : "1"}\n}\n`));
if (existsSync(join(root, probe))) throw Error("probe file exists: " + probe);
const liveBytes = (path: string): Uint8Array | null => existsSync(join(root, path)) ? readFileSync(join(root, path)) : null;
const read = (path: string): Uint8Array | null => bytes.get(path) ?? liveBytes(path);
const published = (path: string): string | null => { const found = liveBytes(path); return found === null ? null : createHash("sha256").update(found).digest("hex"); };
const members = [...bytes.keys()].sort();
const view = { text: (path: string): string | undefined => { const found = read(path); return found === null ? undefined : new TextDecoder().decode(found); } };
const closureStarted = Date.now(), sets = closure.closedSetsV1(members.map((path) => path === lib ? { path, before } : { path, created: true }), { view, facts: adapters.typescriptFactsV1 });
report.sets = sets;
note({ stage: "closure", sets, ms: Date.now() - closureStarted });

const controller = new AbortController();

if (kind === "names") {
  const missing = sets.flatMap((set: any) => set.missing);
  try {
    await gate.runGateV1({ group: "gate-real", members, missing }, {}, controller.signal);
    report.verdict = "not refused";
  } catch (error: any) {
    report.verdict = { refused: error.constructor.name, problems: error.problems ?? String(error) };
  }
  note({ stage: "verdict", verdict: report.verdict });
  finish(missing.some((row: any) => row.path === probe) ? 0 : 1);
}
if (sets.length !== 1 || sets[0].missing.length) throw Error("the two edits are not one closed set");

const workspace = posix.dirname(pick.workspace), artifact = rust.rustKindOfWorkspaceV1(pick.workspace).kind !== "native", packages = [pick.name, ...pick.dependents].join(",");
const lay = (): void => { for (const [path, content] of bytes) { mkdirSync(dirname(join(folder, path)), { recursive: true }); writeFileSync(join(folder, path), content); } };
if (way === "carried" && mode[0] === "prepare") {
  if (folder.startsWith(root + "/")) throw Error("the folder must lie outside the checkout");
  rmSync(folder, { recursive: true, force: true });
  const laid = Date.now(), ran = spawnSync("python3", ["-I", join(import.meta.dir, "crate-folder.py"), workspace, packages, folder, ...artifact ? [] : ["--tests"]], { cwd: root, encoding: "utf8" });
  report.folder = { path: folder, exit: ran.status, output: (ran.stdout + ran.stderr).slice(-3000), ms: Date.now() - laid };
  note({ stage: "folder", ...report.folder as object });
  if (ran.status !== 0) finish(1);
  lay();
  mkdirSync(generated, { recursive: true });
  writeFileSync(preparedFile, JSON.stringify({ crate: pick }));
  finish(0);
}

const environment = { ...process.env, SEMIO_FLEET_RUN_FALLBACK: "off", SEMIO_REPO_SELF_REINSTALL: "off" };
const policy = { ...gate.GATE_POLICY_V1, deadlineMs: runSeconds * 1000 };
const replica = (await load(`${CT}/🧭️replica/🟦️.ts`)).fleetCheckoutReplicaV1(root);
if (replica?.origin === worker) throw Error("the named worker is this machine");
const operationsFile = join(root, ".cache/f/sidecars/build-scheduler.operations.json");
const ours = (): any[] => JSON.parse(readFileSync(operationsFile, "utf8")).operations.filter((row: any) => row.requester === replica?.origin && row.platform.some((property: any) => property.name === "semio-pin" && property.value === worker));
let running = false, action: string | undefined, job: string | undefined, halted: string | undefined, timers: ReturnType<typeof setInterval>[] = [];
const halt = (why: string): void => {
  if (halted) return;
  halted = why;
  note({ stage: "limit", why, job });
  controller.abort(new Error(why));
  const id = job ?? ours().find((row) => row.action.hash === action)?.id;
  if (!id) return note({ stage: "cancel", result: "no job of this run is known to the scheduler" });
  const ran = spawnSync("repo", ["--language=en", "remote-execution", "cancel", id], { encoding: "utf8", timeout: 90000 }), until = Date.now() + 180000;
  while (ours().some((row) => row.id === id) && Date.now() < until) Bun.sleepSync(3000);
  report.cancel = { id, exit: ran.status, output: (ran.stdout + ran.stderr).slice(-1500), gone: !ours().some((row) => row.id === id) };
  note({ stage: "cancel", ...report.cancel as object });
};
for (const signal of ["SIGINT", "SIGTERM"] as const) process.on(signal, () => halt("signal " + signal));
const watch = (digest: string): void => {
  action = digest;
  const began = Date.now();
  timers.push(setInterval(() => {
    let row: any;
    try { row = ours().find((other) => other.action.hash === digest); } catch { return; }
    if (row && !job) { job = row.id; note({ stage: "job", id: job, state: row.stage, declaredMegabytes: row.peakMegabytes }); }
    running ||= row?.stage === "EXECUTING";
    if (!running && Date.now() - began > startSeconds * 1000) halt(`no worker: not executing after ${startSeconds} s`);
  }, 3000));
};
const free = (): void => {
  if (!send) return;
  const held = ours();
  if (held.length) throw Error("a job of this hub is already pinned to the worker: " + held.map((row) => row.id).join(" "));
  timers.push(setTimeout(() => halt(`hard run time of ${runSeconds} s`), runSeconds * 1000));
  if (kind !== "broken") return;
  const good = existsSync(reportName("good")) ? JSON.parse(readFileSync(reportName("good"), "utf8")) : undefined;
  if (!good?.ended || good.way !== way) throw Error("broken is sent only after good has ended on this way");
  report.goodExitCodes = good.exitCodes;
};
const realExecute = async (given: any) => {
  const scheduler = await load(`${B}/🌐️remote-execution/🚀️offload/🔌️client/🟦️.ts`);
  watch(given.action.hash);
  return scheduler.executeOffloadV1({ ...given, onStage: (stage: string, refusals: unknown) => { running ||= stage === "EXECUTING"; note({ stage: "scheduler", state: stage, refusals }); given.onStage?.(stage, refusals); } }).finally(() => { running = true; });
};

if (way === "carried" && mode[0] === "upload") {
  const kept = `${folder}-${kind}`, began = Date.now();
  rmSync(kept, { recursive: true, force: true });
  if (spawnSync("cp", ["-c", "-R", folder, kept]).status !== 0) throw Error("the prepared folder could not be copied");
  for (const [path, content] of bytes) writeFileSync(join(kept, path), content);
  const sessions = await load(`${B}/🌐️remote-execution/🚀️offload/🟦️.ts`), sender = await load(`${RO}/🧳️carried-source/📤️send/🟦️.ts`), carried = await load(`${RO}/🧳️carried-source/🟦️.ts`), state = await load(`${M}/🏃️process/🏗️build/🏠️machine-state/🟦️.ts`).catch(() => load("🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts"));
  const memo = mkdtempSync(join(tmpdir(), "semio-gate-real-")), session = await sessions.openOffloadSessionV1({ root: memo, workspace: root, environment, signal: controller.signal });
  if ("decline" in session) throw Error("no content store: " + session.detail);
  const request = await sender.sendCarriedSourceV1({ source: kept, ledger: state.machinePathV1(root, ".cache", ...carried.CARRIED_SOURCE_POLICY_V1.sent.directory.split("/")), content: session.content, instance: session.instance, signal: controller.signal, onProgress: (progress: any) => note({ stage: "source", ...progress }) });
  rmSync(memo, { recursive: true, force: true });
  const held = JSON.parse(readFileSync(preparedFile, "utf8"));
  writeFileSync(preparedFile, JSON.stringify({ ...held, sources: { ...held.sources, [kind]: { folder: kept, digest: request.manifest, files: request.files, lib: published(lib) } } }));
  report.source = request;
  note({ stage: "uploaded", digest: request.manifest, files: request.files, ms: Date.now() - began });
  finish(0);
}

if (way === "carried") {
  const uploaded = prepared?.sources?.[kind];
  if (send && uploaded?.lib !== published(lib)) throw Error("no uploaded source of this case that stands on the live file: run --upload again");
  if (!uploaded) lay();
  free();
  const binary = realpathSync(Bun.which("repo")!), bound = { ...environment, SEMIO_WORKSPACE_ROOT: root, SEMIO_TOOL_REPO: environment.SEMIO_TOOL_REPO ?? binary, SEMIO_FLEET_NATIVE_READER: environment.SEMIO_TOOL_REPO ?? binary };
  const operations = await load(`${RO}/🔌️client/🟦️.ts`), output = join(homedir(), ".local/share/semio/gate-real-out", kind), memo = mkdtempSync(join(tmpdir(), "semio-gate-real-"));
  const outputs = await load(`${B}/🌐️remote-execution/🚀️offload/🔌️client/🟦️.ts`);
  rmSync(output, { recursive: true, force: true });
  const ports = dry ? {
    openSession: async () => ({ endpoint: "dry", instance: "dry", executionToken: "dry", content: {} }),
    sendSource: async () => ({ version: 1, manifest: "0".repeat(64), bytes: 1, files: 1 }),
    ship: async (given: any) => {
      report.platform = given.platform;
      report.request = JSON.parse(readFileSync(given.spec.files.get(policyOf.CHECKOUT_TEST_POLICY_V1.request.path), "utf8"));
      return { digest: { hash: "0".repeat(64), size_bytes: 0 }, release: async () => {}, repair: async () => undefined };
    },
    execute: async () => ({ kind: "declined", reason: "worker-policy", detail: "dry run: nothing is sent" }),
  } : {
    execute: realExecute,
    read: async (...given: unknown[]) => {
      const out = await outputs.readOffloadOutputsV1(...given);
      report.raw = { actionExit: out.exitCode, peakMegabytes: out.peakMegabytes, phases: out.phases, answer: out.stdout.toString("utf8") };
      return out;
    },
  };
  const sentAt = Date.now();
  const outcome = await operations.runRemoteOperationV1({
    root, memoRoot: memo, environment: bound, id: "cargo carried", target: { kind: "worker", name: worker }, platform: "darwin-arm64", source: uploaded?.digest ?? folder, output, language: "en",
    arguments: { action: "check", configuration: "prototype", parallelism: "1", packages, [artifact ? "lib" : "tests"]: true, workspace: [workspace] },
    budget: { seconds: runSeconds, memoryMegabytes: 1536 }, signal: controller.signal, ports,
    onSource: (progress: any) => note({ stage: "source", ...progress }),
    onPhase: (phase: string) => note({ stage: "phase", phase }),
    onOutput: (text: string) => note({ stage: "output", text }),
    onDeclined: (at: string, category: string, detail: unknown) => note({ stage: "declined", at, category, detail }),
  });
  timers.forEach(clearTimeout);
  rmSync(memo, { recursive: true, force: true });
  report.outcome = outcome;
  report.seconds_job = (Date.now() - sentAt) / 1000;
  note({ stage: "outcome", outcome });
  if (dry) finish(report.request ? 0 : 1);
  const raw: any = report.raw, answer = raw ? JSON.parse(raw.answer) : undefined;
  const log = existsSync(join(output, "cargo.log")) ? readFileSync(join(output, "cargo.log"), "utf8") : answer?.tail?.stderr ?? "";
  const errors = [...log.matchAll(/^error(?:\[(E\d+)\])?: (.*)\n(?:\s*-->\s*(.+?):(\d+):(\d+))?/gm)].map((found) => ({ code: found[1], message: found[2], file: found[3], line: found[4] ? Number(found[4]) : undefined }))
    .filter((error) => !error.message!.startsWith("could not compile"));
  report.ended = Boolean(answer) && !halted;
  report.exitCodes = { action: raw?.actionExit, cargo: answer?.exitCode };
  report.workerSeconds = answer?.seconds;
  report.workerPeakMegabytes = raw?.peakMegabytes ?? "not in the answer";
  report.errors = errors;
  if (kind === "broken") report.exactlyThePlantedError = errors.length === 1 && errors[0]!.code === "E0308" && errors[0]!.line === 4 && Boolean(errors[0]!.file?.endsWith("🩺️gate-probe.rs"));
  note({ stage: "answer", exitCodes: report.exitCodes, goodExitCodes: report.goodExitCodes, seconds: report.seconds_job, workerSeconds: report.workerSeconds, workerPeakMegabytes: report.workerPeakMegabytes, errors, exactlyThePlantedError: report.exactlyThePlantedError });
  if (halted) finish(halted.startsWith("no worker") ? 4 : 5);
  if (!answer) finish(4);
  finish(kind === "good" ? (answer.exitCode === 0 ? 0 : 1) : report.exactlyThePlantedError ? 0 : 1);
}

const standIn = async (request: any) => {
  const worked = await load(`${CT}/👷️worker/🟦️.ts`), text = (await load(`${CT}/🧾️text/🟦️.ts`)).stagedTextDigestV1, outputs: any = {};
  let shipped: Map<string, string> | undefined, inputs = new Map<string, Uint8Array>();
  const ports = {
    replica,
    openSession: async () => ({ endpoint: "dry", instance: "dry", executionToken: "dry", content: { readActionResult: async () => undefined } }),
    ship: async (input: any) => {
      shipped = input.spec.files;
      inputs = new Map([...shipped!].map(([name, path]) => [name, readFileSync(path)]));
      report.platform = input.platform;
      report.request = JSON.parse(new TextDecoder().decode(inputs.get(policyOf.CHECKOUT_TEST_POLICY_V1.request.path)));
      return { digest: { hash: "0".repeat(64), size: 0 }, release: async () => {}, repair: async () => undefined };
    },
    execute: async () => {
      const value: any = report.request;
      const capability = worked.createCheckoutTestsV1({
        root, repo: "repo", environment,
        replica: { origin: worker, ready: async () => ({ ready: true, detail: "" }), cut: async () => value.cut, digest: published },
        overlay: async (asked: any) => ({ directory: root, text: () => text(asked.entries), dispose: () => {} }),
      });
      const begun = await capability.begin(inputs.get(policyOf.CHECKOUT_TEST_POLICY_V1.request.path)!, controller.signal, async (name: string) => inputs.get(name)!);
      report.workerDecision = begun.kind === "run" ? { kind: "run", argv: begun.argv } : begun;
      note({ stage: "worker-decision", decision: report.workerDecision });
      if (begun.kind !== "run") return { kind: "declined", reason: "worker-policy", detail: begun.message };
      const code = kind === "broken" ? 101 : 0;
      const lines = [
        ...(kind === "broken" ? [{ reason: "compiler-message", package_id: `path+file:///x#${pick.name}@0.1.0`, target: { kind: ["lib"], name: pick.name }, message: { level: "error", message: "mismatched types", code: { code: "E0308" }, spans: [{ is_primary: true, file_name: posix.relative(posix.dirname(pick.workspace), probe), line_start: 4 }] } }] : []),
        ...(kind === "good" ? [pick.name, ...pick.dependents].map((name) => ({ reason: "compiler-artifact", package_id: `path+file:///x#${name}@0.1.0` })) : []),
        { reason: "build-finished", success: code === 0 },
      ];
      Object.assign(outputs, await begun.finish({ exitCode: code, stdout: new TextEncoder().encode(lines.map((line) => JSON.stringify(line)).join("\n")), stderr: new TextEncoder().encode(code ? "error: could not compile\n" : "") }));
      return { kind: "done", origin: worker, actionResult: { execution_metadata: undefined } };
    },
    read: async () => {
      report.raw = { actionExit: outputs.exitCode, stdout: new TextDecoder().decode(outputs.stdout) };
      return { stdout: Buffer.from(outputs.stdout), stderr: Buffer.from(outputs.stderr), exitCode: outputs.exitCode };
    },
  };
  return client.offloadCheckoutTestV1({ ...request, target: { platform: "darwin-arm64", worker }, ports });
};

const offload = async (request: any) => {
  report.sentFiles = [...request.overlay.value.entries];
  if (dry) return standIn(request);
  free();
  const reader = await load(`${B}/🌐️remote-execution/🚀️offload/🔌️client/🟦️.ts`);
  return client.offloadCheckoutTestV1({
    ...request, target: { platform: "darwin-arm64", worker }, retryMilliseconds: 0,
    ports: { execute: realExecute, read: async (...given: unknown[]) => {
      const out = await reader.readOffloadOutputsV1(...given);
      report.raw = { actionExit: out.exitCode, peakMegabytes: out.peakMegabytes, phases: out.phases, stdout: out.stdout.toString("utf8"), stderr: out.stderr.toString("utf8").slice(-20000) };
      return out;
    } },
  });
};

const ports = fleet.gateFleetPortsV1({
  root, environment, members, published, read, policy, graph: () => graph,
  progress: (event: any) => note(event),
  offload: async (request: any) => {
    const asked = Date.now(), outcome = await offload(request);
    report.outcome = outcome;
    note({ stage: "outcome", ms: Date.now() - asked, outcome });
    if (outcome.kind !== "done") controller.abort(new Error(`${outcome.kind === "local" ? outcome.reason : outcome.kind}: no verdict; nothing is sent again`));
    return outcome;
  },
});

const planStarted = Date.now(), present = new Set(members), query = gate.gateQueryV1(members, present, policy), facts = await ports.plan(query, controller.signal), checks = gate.gatePlanV1(members, present, facts, policy);
report.plan = { query, facts, checks, ms: Date.now() - planStarted };
note({ stage: "plan", checks, ms: Date.now() - planStarted });
if (mode[0] === "plan") finish(0);
if (checks.length !== 1 || checks[0].kind !== "cargo") throw Error("expected exactly one cargo check, that is one job");

try {
  report.verdict = await gate.runGateV1({ group: "gate-real", members }, ports, controller.signal);
  note({ stage: "verdict", verdict: report.verdict });
} catch (error: any) {
  report.aborted = String(error?.message ?? error);
  note({ stage: "aborted", why: report.aborted });
}
timers.forEach(clearTimeout);
const raw: any = report.raw;
let parsed: any;
try { parsed = raw && JSON.parse(raw.stdout); } catch {}
report.ended = Boolean(parsed) && !halted;
report.exitCodes = { action: raw?.actionExit, cargo: parsed?.result?.exitCode };
report.workerPeakMegabytes = raw?.peakMegabytes ?? "not in the answer";
report.errors = Object.values(parsed?.result?.errors ?? {});
if (kind === "broken") report.exactlyThePlantedError = (report.errors as any[]).length === 1 && (report.errors as any[])[0].code === "E0308" && (report.errors as any[])[0].line === 4 && Boolean((report.errors as any[])[0].file?.endsWith("🩺️gate-probe.rs"));
if (report.aborted && parsed?.result?.exitCode === 101) report.ifExit101WereAccepted = fleet.gateResultV1(checks[0], { kind: "done", origin: parsed.origin, result: parsed.result, exitCode: 101, stderr: "", streamed: false, seconds: 0 }, replica?.origin ?? "", policy, { workspace: pick.workspace, names: new Map(facts.crates.map((row: any) => [row.directory, row.name])) });
note({ stage: "answer", exitCodes: report.exitCodes, goodExitCodes: report.goodExitCodes, workerPeakMegabytes: report.workerPeakMegabytes, errors: report.errors, exactlyThePlantedError: report.exactlyThePlantedError });
finish(halted ? (halted.startsWith("no worker") ? 4 : 5) : report.aborted ? 4 : (report.verdict as any)?.kind === (kind === "good" ? "passed" : "red") ? 0 : 1);
