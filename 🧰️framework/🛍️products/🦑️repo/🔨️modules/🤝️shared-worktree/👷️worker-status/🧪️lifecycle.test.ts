import {expect, test} from "bun:test";
import {spawnSync} from "node:child_process";
import {appendFileSync, chmodSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname, join} from "node:path";
import {readTopologyV1} from "../🗺️topology/🟦️.ts";
import {drainWorkerStatusV1, installWorkerStatusV1, pickWorkerStatusProgramV1, renderWorkerStatusAgentV1, rollbackWorkerStatusV1, startWorkerStatusV1, stopWorkerStatusV1, withWorkerStatusProgramV1, workerStatusClientDigestV1, workerStatusHostFileV1, workerStatusHostPreflightV1, workerStatusProgramsV1, workerStatusStateV1, type WorkerStatusHostFileV1, type WorkerStatusPortsV1} from "./🍎️macos/🟦️.ts";
import {runWorkerStatusScriptV1} from "./📜️script.ts";
import {workerStatusImplementationV1, workerStatusLifecycleV1} from "./🟨️status.mjs";
import hostCases from "./🧪️host-preflight.json" with {type: "json"};
import cancellations from "./🧪️install-cancellation.json" with {type: "json"};

type Fake = {ports: WorkerStatusPortsV1; calls: string[]; progress: string[]; launchd: {loaded: boolean; running: boolean; startedAtMs: number}; life: {loaded: boolean; running: boolean; exit: number | null; marker: string | null}; options: {buildFails?: boolean; selfTestFails?: boolean; neverAnswers?: boolean; staleAnswers?: boolean; refused?: string[]; agentLog?: string; hostFile?: WorkerStatusHostFileV1; lifeHangs?: boolean; lifeExits?: boolean}; dispose: () => void};

const unescape = (text: string): string => text.replaceAll("&lt;", "<").replaceAll("&gt;", ">").replaceAll("&amp;", "&");

const fake = (options: Fake["options"] = {}): Fake => {
  const root = mkdtempSync(join(tmpdir(), "worker-status-lifecycle-")), calls: string[] = [], progress: string[] = [], launchd = {loaded: false, running: false, startedAtMs: 0}, life: Fake["life"] = {loaded: false, running: false, exit: null, marker: null};
  const run: WorkerStatusPortsV1["run"] = (command, args) => {
    calls.push(`${command} ${args[0] ?? ""}`);
    if (args[0] === "--version" && command.endsWith("/repo")) return options.refused?.includes(command) ? {status: 2, stdout: "", stderr: "Repository installation unavailable: Managed repository installation required\n"} : {status: 0, stdout: "repo launcher\n", stderr: ""};
    if (command === "xcrun") {
      if (options.buildFails) return {status: 1, stdout: "", stderr: "error: no compiler"};
      const output = args[args.indexOf("-o") + 1]!;
      mkdirSync(dirname(output), {recursive: true});
      writeFileSync(output, `#!/bin/sh\n[ "$1" = --self-test ] && [ -f "$2" ] && exit ${options.selfTestFails ? 1 : 0}\nexit 2\n`);
      chmodSync(output, 0o755);
      return {status: 0, stdout: "", stderr: ""};
    }
    if (command === "codesign") return {status: 0, stdout: "", stderr: ""};
    if (command === "ditto") {const out = spawnSync("cp", ["-R", args[0]!, args[1]!], {encoding: "utf8"}); return {status: out.status ?? 1, stdout: "", stderr: out.stderr};}
    if (command === "launchctl" && (args[1]?.endsWith(".life") || args[2]?.endsWith(join("life", "agent.plist")))) {
      calls[calls.length - 1] = `launchctl ${args[0]}.life`;
      if (args[0] === "print") return life.loaded ? {status: 0, stdout: `\tstate = ${life.running ? "running" : "not running"}\n${life.exit === null ? "\tlast exit code = (never exited)\n" : `\tlast exit code = ${life.exit}\n`}`, stderr: ""} : {status: 113, stdout: "", stderr: "Could not find service"};
      if (args[0] === "bootout") {Object.assign(life, {loaded: false, running: false, exit: null, marker: null}); return {status: 0, stdout: "", stderr: ""};}
      if (args[0] === "bootstrap") {
        const marker = unescape(/<string>life<\/string><string>([^<]*)<\/string>/u.exec(readFileSync(args[2]!, "utf8"))![1]!);
        Object.assign(life, {loaded: true, marker, running: !options.lifeExits, exit: null});
        if (options.lifeExits) life.exit = 1;
        else if (!options.lifeHangs) {writeFileSync(marker, "{}"); Object.assign(life, {running: false, exit: 0});}
        return {status: 0, stdout: "", stderr: ""};
      }
    }
    if (command === "launchctl") {
      if (args[0] === "print") return launchd.loaded ? {status: 0, stdout: launchd.running ? `\tstate = running\n\tpid = 4242\n${options.agentLog === undefined ? "" : "\truns = 7\n\tlast exit code = 2\n"}` : "\tstate = not running\n", stderr: ""} : {status: 113, stdout: "", stderr: "Could not find service"};
      if (args[0] === "bootstrap") {if (options.agentLog !== undefined) {mkdirSync(join(ports.home, "Library", "Logs"), {recursive: true}); appendFileSync(join(ports.home, "Library", "Logs", "semio-fleet-worker-status.log"), `${options.agentLog}\n`);} launchd.loaded = true; launchd.running = true; launchd.startedAtMs = Date.now(); return {status: 0, stdout: "", stderr: ""};}
      if (args[0] === "kickstart") {if (!launchd.running && launchd.loaded) launchd.startedAtMs = Date.now(); launchd.running = launchd.loaded; return {status: launchd.loaded ? 0 : 113, stdout: "", stderr: ""};}
      if (args[0] === "bootout") {launchd.loaded = false; launchd.running = false; return {status: 0, stdout: "", stderr: ""};}
    }
    const out = spawnSync(command, [...args], {encoding: "utf8"});
    return {status: out.status ?? 1, stdout: out.stdout ?? "", stderr: out.stderr ?? ""};
  };
  const ports: WorkerStatusPortsV1 = {uid: 501, user: "worker", home: join(root, "home"), directory: join(root, "home", "status"), run, hostFile: () => options.hostFile ?? "executable", progress: text => {progress.push(`${text.en} / ${text.de}`);},
    identity: async () => launchd.running && !options.neverAnswers ? {pid: 4242, startedAtMs: options.staleAnswers ? 0 : launchd.startedAtMs, implementation: workerStatusImplementationV1(), client: {state: "running", pid: 4343, restarts: 0}, draining: false} : undefined,
    drain: async () => {calls.push("drain"); if (!launchd.running) return false; launchd.running = false; return true;},
    probe: async () => `${join(root, "home", "status", "status.sock")} probe failed: ENOENT`,
    sleep: async () => {}};
  return {ports, calls, progress, launchd, life, options, dispose: () => rmSync(root, {recursive: true, force: true})};
};

const plist = (language: "en" | "de", home = "/Users/worker & co") => renderWorkerStatusAgentV1(readTopologyV1(), "g1", {home, user: "worker", worktree: `${home}/Documents/semio`, language});
const target = (ports: WorkerStatusPortsV1) => join(ports.home, "Library", "LaunchAgents", "tech.semio.fleet.worker-status.plist");

for (const fixture of cancellations) test(`an interrupted install offers no success: ${fixture.cancelAt}`, async () => {
  const machine = fake({neverAnswers: fixture.cancelAt === "during-silence", lifeHangs: fixture.cancelAt === "during-life"});
  const controller = new AbortController(), interrupted = Error(fixture.cancelAt), actions: string[] = [];
  const original = machine.ports;
  const ports: WorkerStatusPortsV1 = {
    ...original,
    run: (command, args, environment) => {
      if (command === "xcrun") actions.push("compile");
      if (args[0] === "--self-test") actions.push("proof");
      if (command === "ditto") actions.push("place");
      if (command === "launchctl" && ["bootstrap", "kickstart", "bootout"].includes(args[0]!)) actions.push(args[1]?.endsWith(".life") || args[2]?.endsWith(join("life", "agent.plist")) ? `life-${args[0]}` : args[0]!);
      return original.run(command, args, environment);
    },
    sign: async () => {
      actions.push("sign");
      if (fixture.cancelAt === "during-sign") controller.abort(interrupted);
      return {state: "signed"};
    },
    sleep: async () => {
      actions.push("poll");
      if (fixture.cancelAt === "during-silence" || fixture.cancelAt === "during-life") {controller.abort(interrupted); controller.signal.throwIfAborted();}
    },
    identity: async () => {
      const identity = await original.identity();
      if (identity !== undefined) {
        actions.push("answer");
        if (fixture.cancelAt === "with-fresh-identity") controller.abort(interrupted);
      }
      return identity;
    },
  };
  try {
    await expect(installWorkerStatusV1(ports, plist("en"), "en", controller.signal)).rejects.toBe(interrupted);
    expect(actions).toEqual(fixture.actions);
    expect(existsSync(target(ports))).toBe(fixture.placed);
    expect(readdirSync(join(ports.directory, "build", workerStatusClientDigestV1()))).toEqual(fixture.built ? ["SemioWorkerStatus.app"] : []);
    expect(machine.life.loaded).toBe(false);
    expect(existsSync(join(ports.directory, "life"))).toBe(false);
    Object.assign(machine.options, {neverAnswers: false, lifeHangs: false});
    expect((await installWorkerStatusV1(original, plist("en"), "en")).action).toBe(fixture.placed ? "unchanged" : "installed");
  } finally {machine.dispose();}
});

test("the rendered agent is a valid property list of the graphical session that restarts only after a failure and carries the language", () => {
  const text = plist("de");
  const lint = spawnSync("plutil", ["-lint", "-"], {input: text, encoding: "utf8"});
  if (lint.error === undefined) expect(lint.stdout).toContain("OK");
  expect(text).toContain("<key>LimitLoadToSessionType</key><array><string>Aqua</string></array>");
  expect(text).toContain("<key>KeepAlive</key><true/>"); expect(text).not.toContain("SuccessfulExit");
  expect(text).toContain("<key>SEMIO_LANGUAGE</key><string>de</string>");
  expect(text).toContain("<key>SEMIO_HOST_CAPACITY</key><string>off</string>");
  expect(text).toContain("<string>/usr/local/bin/repo</string><string>./📜️script.ts</string><string>serve</string><string>--client</string><string>/Users/worker &amp; co/Library/Application Support/semio/fleet/worker-status/SemioWorkerStatus.app/Contents/MacOS/SemioWorkerStatus</string>");
  expect(text).toContain("<key>WorkingDirectory</key><string>/Users/worker &amp; co/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status</string>");
  expect(text).not.toContain("__WORKER_");
});

test("install proves the client, boots the agent, is idempotent when repeated, and a change can be rolled back and forward", async () => {
  const machine = fake();
  try {
    const first = await installWorkerStatusV1(machine.ports, plist("en"), "en");
    expect(first).toMatchObject({action: "installed", loaded: true, jobPid: 4242, previous: false, identity: {pid: 4242}});
    expect(readFileSync(target(machine.ports), "utf8")).toBe(plist("en"));
    expect(machine.calls.filter(call => call === "launchctl bootstrap")).toHaveLength(1);
    const again = await installWorkerStatusV1(machine.ports, plist("en"), "en");
    expect(again.action).toBe("unchanged");
    expect(machine.calls.filter(call => call === "launchctl bootstrap" || call === "xcrun swiftc")).toHaveLength(2);
    const changed = await installWorkerStatusV1(machine.ports, plist("de"), "de");
    expect(changed).toMatchObject({action: "installed", previous: true});
    expect(readFileSync(target(machine.ports), "utf8")).toBe(plist("de"));
    const back = await rollbackWorkerStatusV1(machine.ports);
    expect(back.action).toBe("rolled-back");
    expect(readFileSync(target(machine.ports), "utf8")).toBe(plist("en"));
    const forward = await rollbackWorkerStatusV1(machine.ports);
    expect(forward.action).toBe("rolled-back");
    expect(readFileSync(target(machine.ports), "utf8")).toBe(plist("de"));
    expect(await workerStatusStateV1(machine.ports)).toMatchObject({action: "running", identity: {client: {state: "running"}}});
    expect(await drainWorkerStatusV1(machine.ports)).toMatchObject({action: "drained", loaded: true});
    expect(await startWorkerStatusV1(machine.ports)).toMatchObject({action: "started"});
    expect(await stopWorkerStatusV1(machine.ports)).toMatchObject({action: "stopped", loaded: false});
    expect(existsSync(target(machine.ports))).toBe(true);
    expect(await workerStatusStateV1(machine.ports)).toMatchObject({action: "stopped"});
  } finally {machine.dispose();}
});

test("a service that does not answer after install is replaced by the previous one, or kept loaded and retried when there is none", async () => {
  const machine = fake();
  try {
    expect((await installWorkerStatusV1(machine.ports, plist("en"), "en")).action).toBe("installed");
    machine.options.neverAnswers = true;
    const restored = await installWorkerStatusV1(machine.ports, plist("de"), "de");
    expect(restored.action).toBe("restored");
    expect(readFileSync(target(machine.ports), "utf8")).toBe(plist("en"));
    expect(machine.launchd.loaded).toBe(true);
  } finally {machine.dispose();}
  const fresh = fake({neverAnswers: true});
  try {
    const failed = await installWorkerStatusV1(fresh.ports, plist("en"), "en");
    expect(failed.action).toBe("failed");
    expect(existsSync(target(fresh.ports))).toBe(true);
    expect(fresh.launchd.loaded).toBe(true);
    expect(failed.notice.en).toContain("stays loaded");
  } finally {fresh.dispose();}
});

test("a first start that answers late is started again with a doubling backoff and a refused launchctl call is named", async () => {
  const machine = fake(), asked: number[] = [];
  machine.ports = {...machine.ports, sleep: async milliseconds => {asked.push(milliseconds);}, identity: (() => {let silent = 400; return async () => machine.launchd.running && --silent < 0 ? {pid: 4242, startedAtMs: machine.launchd.startedAtMs, implementation: workerStatusImplementationV1(), client: {state: "running", pid: 4343, restarts: 0}, draining: false} : undefined;})()};
  try {
    expect((await installWorkerStatusV1(machine.ports, plist("en"), "en")).action).toBe("installed");
    expect(asked.filter(milliseconds => milliseconds >= 10000)).toEqual([10000]);
  } finally {machine.dispose();}
  const refused = fake({neverAnswers: true}), sleeps: number[] = [], original = refused.ports.run;
  refused.ports = {...refused.ports, sleep: async milliseconds => {sleeps.push(milliseconds);}, run: (command, args, environment) => command === "launchctl" && args[0] === "bootstrap" && args[2] === target(refused.ports) ? {status: 5, stdout: "", stderr: "Bootstrap failed: 5: Input/output error"} : original(command, args, environment)};
  try {
    const failed = await installWorkerStatusV1(refused.ports, plist("en"), "en");
    expect(failed.action).toBe("failed");
    expect(failed.notice.en).toContain("launchctl bootstrap 5: Bootstrap failed");
    expect(failed.notice.de).toContain("launchctl bootstrap 5: Bootstrap failed");
    expect(sleeps.filter(milliseconds => milliseconds >= 10000)).toEqual([10000, 20000]);
  } finally {refused.dispose();}
});

test("an instance that answered before the boot is not taken for the new service, whatever implementation it reports", async () => {
  const machine = fake();
  try {
    expect((await installWorkerStatusV1(machine.ports, plist("en"), "en")).action).toBe("installed");
    machine.options.staleAnswers = true;
    expect((await installWorkerStatusV1(machine.ports, plist("de"), "de")).action).toBe("restored");
    expect(readFileSync(target(machine.ports), "utf8")).toBe(plist("en"));
  } finally {machine.dispose();}
});

test("a client that fails to build or to prove itself changes nothing, and rollback without a previous pair is refused", async () => {
  for (const options of [{buildFails: true}, {selfTestFails: true}]) {
    const machine = fake(options);
    try {
      const outcome = await installWorkerStatusV1(machine.ports, plist("en"), "en");
      expect(outcome.action).toBe("failed");
      expect(outcome.notice.en).toContain(options.buildFails ? "swiftc 1" : "self-test 1");
      expect(existsSync(target(machine.ports))).toBe(false);
      expect(machine.calls.some(call => call.startsWith("launchctl bootstrap"))).toBe(false);
      expect((await rollbackWorkerStatusV1(machine.ports)).action).toBe("refused");
      expect((await startWorkerStatusV1(machine.ports)).action).toBe("refused");
    } finally {machine.dispose();}
  }
});

const vectors = JSON.parse(readFileSync(join(import.meta.dir, "🧪️program.json"), "utf8")) as {pick: {name: string; statuses: Record<string, number>; expected: string | null}[]; replace: {name: string; plist: string; program: string; link: string; expected: string}[]};

test("the program of the agent is the first candidate that runs, by the shared vectors and an independent shell oracle", () => {
  const root = mkdtempSync(join(tmpdir(), "worker-status-program-"));
  try {
    for (const row of vectors.pick) {
      const names = Object.keys(row.statuses), candidates = names.map(name => join(root, row.name.replaceAll(" ", "-"), name, "repo"));
      names.forEach((name, index) => {mkdirSync(dirname(candidates[index]!), {recursive: true}); writeFileSync(candidates[index]!, `#!/bin/sh\nexit ${row.statuses[name]}\n`); chmodSync(candidates[index]!, 0o755);});
      const run: WorkerStatusPortsV1["run"] = (command, args) => {const out = spawnSync(command, [...args], {encoding: "utf8"}); return {status: out.status ?? 1, stdout: out.stdout ?? "", stderr: out.stderr ?? String(out.error ?? "")};};
      const picked = pickWorkerStatusProgramV1(run, candidates), oracle = spawnSync("/bin/sh", ["-c", 'for c in "$@"; do if "$c" --version >/dev/null 2>&1; then echo "$c"; exit 0; fi; done'], {encoding: "utf8"});
      const expected = row.expected === null ? undefined : candidates[names.indexOf(row.expected)];
      expect("program" in picked ? picked.program : undefined).toBe(expected);
      expect(spawnSync("/bin/sh", ["-c", 'for c in "$@"; do if "$c" --version >/dev/null 2>&1; then echo "$c"; exit 0; fi; done', "sh", ...candidates], {encoding: "utf8"}).stdout.trim() || undefined).toBe(expected);
      if (oracle.error !== undefined) throw oracle.error;
      if (row.expected === null) expect("error" in picked ? candidates.every(candidate => picked.error.includes(candidate)) : false).toBe(true);
    }
    for (const row of vectors.replace) {
      expect(withWorkerStatusProgramV1(row.plist, row.program, row.link)).toBe(row.expected);
      const other = spawnSync("python3", ["-I", "-c", "import re,sys\nplist,program,link=sys.argv[1:4]\ne=lambda s:s.replace('&','&amp;').replace('<','&lt;').replace('>','&gt;')\nprint(re.sub(r'(<key>ProgramArguments</key><array>)(.*?)(</array>)',lambda m:m.group(1)+m.group(2).replace('<string>'+e(link)+'</string>','<string>'+e(program)+'</string>',1)+m.group(3),plist,count=1,flags=re.S),end='')", row.plist, row.program, row.link], {encoding: "utf8"});
      if (other.error === undefined) expect(other.stdout).toBe(row.expected);
    }
  } finally {rmSync(root, {recursive: true, force: true});}
});

test("a link to the native dispatcher that refuses to run through it is replaced by the launcher of the account before anything is swapped", async () => {
  const machine = fake({refused: ["/usr/local/bin/repo"]});
  try {
    const launcher = workerStatusProgramsV1(machine.ports.home)[1]!;
    const installed = await installWorkerStatusV1(machine.ports, plist("en"), "en");
    expect(installed.action).toBe("installed");
    expect(readFileSync(target(machine.ports), "utf8")).toBe(withWorkerStatusProgramV1(plist("en"), launcher));
    expect((await installWorkerStatusV1(machine.ports, plist("en"), "en")).action).toBe("unchanged");
  } finally {machine.dispose();}
  const none = fake(), original = none.ports.run;
  try {
    none.ports = {...none.ports, run: (command, args, environment) => args[0] === "--version" ? {status: 2, stdout: "", stderr: "refused\nsecond line"} : original(command, args, environment)};
    const outcome = await installWorkerStatusV1(none.ports, plist("en"), "en");
    expect(outcome.action).toBe("failed");
    for (const candidate of workerStatusProgramsV1(none.ports.home)) expect(outcome.notice.en).toMatch(new RegExp(`${RegExp.escape(candidate)}: 2 refused(;|$)`, "u"));
    expect(outcome.notice.de).toContain("Kein repo-Programm");
    expect(existsSync(target(none.ports))).toBe(false);
    expect(none.calls.some(call => call.startsWith("launchctl bootstrap") || call.startsWith("launchctl bootout"))).toBe(false);
  } finally {none.dispose();}
});

test("a silent service always carries its concrete trouble: the launchd state, the socket probe and the last lines of the agent log", async () => {
  const machine = fake({neverAnswers: true, agentLog: "Repository installation unavailable / Repository-Installation nicht verfügbar: Managed repository installation required"});
  try {
    const failed = await installWorkerStatusV1(machine.ports, plist("en"), "en");
    expect(failed.action).toBe("failed");
    for (const text of [failed.notice.en, failed.notice.de]) {
      expect(text).toContain("launchd state=running pid=4242 runs=7 last exit code=2");
      expect(text).toContain("probe failed: ENOENT");
      expect(text).toContain("agent log: Repository installation unavailable");
    }
  } finally {machine.dispose();}
  const quiet = fake({neverAnswers: true});
  try {
    expect((await installWorkerStatusV1(quiet.ports, plist("en"), "en")).notice.en).toContain("agent log: nothing written since the start");
    expect((await installWorkerStatusV1(quiet.ports, plist("de"), "de")).notice.en).toMatch(/previous one was put back but does not answer either: .*launchd state=running/u);
  } finally {quiet.dispose();}
});

for (const [hostFile, state] of [["missing", "host-missing"], ["not-executable", "host-not-executable"]] as const) test(`a consent host that is ${hostFile} fails fast as ${state}, reported once, and never touches the running service or the previous slot`, async () => {
  const machine = fake();
  try {
    expect((await installWorkerStatusV1(machine.ports, plist("en"), "en")).action).toBe("installed");
    const previous = join(machine.ports.directory, "previous");
    mkdirSync(previous, {recursive: true}); writeFileSync(join(previous, "keep"), "untouched");
    const before = readFileSync(target(machine.ports), "utf8"), calls = machine.calls.length;
    machine.options.hostFile = hostFile;
    const first = await installWorkerStatusV1(machine.ports, plist("de"), "de");
    expect(first).toMatchObject({action: state, loaded: true, identity: {pid: 4242}, episode: {state, first: true}});
    for (const text of [first.notice.en, first.notice.de]) {expect(text).toContain("/SemioFleetHost.app/Contents/MacOS/SemioFleetHost"); expect(text).toContain("identity/📜️script.ts ensure");}
    const again = await installWorkerStatusV1(machine.ports, plist("de"), "de");
    expect(again).toMatchObject({action: state, episode: {state, first: false, sinceMs: first.episode!.sinceMs}});
    expect(machine.launchd.running).toBe(true);
    expect(readFileSync(target(machine.ports), "utf8")).toBe(before);
    expect(readFileSync(join(previous, "keep"), "utf8")).toBe("untouched");
    expect(machine.calls.slice(calls).filter(call => /^(drain|launchctl (bootout|bootstrap|kickstart)|xcrun)/u.test(call))).toEqual([]);
    machine.options.hostFile = "executable";
    expect((await installWorkerStatusV1(machine.ports, plist("de"), "de")).action).toBe("installed");
    expect(existsSync(join(machine.ports.directory, "episode.json"))).toBe(false);
  } finally {machine.dispose();}
});

for (const [state, action] of [["grant-pending", "consent-pending"], ["missing", "host-missing"], ["not-applicable", "host-not-applicable"], ["built", "installed"], ["present", "installed"]] as const) test(`a host readiness record ${state} gives ${action}${action === "installed" ? ", draining the old service only after the new one lives" : " before anything is built, loaded or drained"}`, async () => {
  const machine = fake();
  try {
    expect((await installWorkerStatusV1(machine.ports, plist("en"), "en")).action).toBe("installed");
    const calls = machine.calls.length, record = {state, app: "/Users/worker & co/Library/Application Support/semio/fleet/host/SemioFleetHost.app", pending: ["documents-folder" as const], en: `record ${state} en.`, de: `record ${state} de.`};
    const outcome = await installWorkerStatusV1({...machine.ports, hostState: async () => record}, plist("de"), "de");
    expect(outcome.action).toBe(action);
    if (action === "installed") {
      const order = machine.calls.slice(calls).filter(call => ["launchctl bootstrap.life", "drain", "launchctl bootstrap"].includes(call));
      expect(order).toEqual(["launchctl bootstrap.life", "drain", "launchctl bootstrap"]);
      return;
    }
    expect(outcome).toMatchObject({identity: {pid: 4242}, episode: {state: action, first: true}});
    expect(outcome.notice.en).toContain(record.en); expect(outcome.notice.de).toContain(record.de);
    if (state === "grant-pending") for (const text of [outcome.notice.en, outcome.notice.de]) {expect(text).toContain(`${record.app}/Contents/MacOS/SemioFleetHost`); expect(text).toContain("/Users/worker & co/Documents ");}
    expect(machine.calls.slice(calls).filter(call => /^(drain|launchctl (bootout|bootstrap|kickstart)|xcrun)/u.test(call))).toEqual([]);
    expect(machine.launchd.running).toBe(true);
    expect(readFileSync(target(machine.ports), "utf8")).toBe(plist("en"));
  } finally {machine.dispose();}
});

test("the host preflight gives the state of every shared vector", () => {
  for (const row of hostCases) {
    const asked: string[] = [];
    expect(workerStatusHostPreflightV1(row.plist, path => {asked.push(path); return row.file as WorkerStatusHostFileV1;}), row.name).toBe(row.expected as ReturnType<typeof workerStatusHostPreflightV1>);
    if (row.name === "host-ready") expect(asked[0]).toContain("/Users/A & B/");
  }
});

test("the host file is told apart for real: missing, a folder, not executable, executable", () => {
  const root = mkdtempSync(join(tmpdir(), "worker-status-host-"));
  try {
    const path = join(root, "SemioFleetHost.app", "Contents", "MacOS", "SemioFleetHost"), agent = `<key>ProgramArguments</key><array><string>${path}</string></array>`;
    expect([workerStatusHostFileV1(path), workerStatusHostPreflightV1(agent)]).toEqual(["missing", "host-missing"]);
    mkdirSync(path, {recursive: true});
    expect([workerStatusHostFileV1(path), workerStatusHostPreflightV1(agent)]).toEqual(["not-executable", "host-not-executable"]);
    rmSync(path, {recursive: true}); writeFileSync(path, "host"); chmodSync(path, 0o644);
    expect([workerStatusHostFileV1(path), workerStatusHostPreflightV1(agent)]).toEqual(["not-executable", "host-not-executable"]);
    chmodSync(path, 0o755);
    expect([workerStatusHostFileV1(path), workerStatusHostPreflightV1(agent)]).toEqual(["executable", "ready"]);
    expect(workerStatusHostFileV1(join(path, "below"))).toBe("missing");
  } finally {rmSync(root, {recursive: true, force: true});}
});

test("a new service held by a pending consent is consent-pending: the old one keeps running, progress is shown, the probe stays loaded, it is reported once, and a granted consent is taken over", async () => {
  const machine = fake();
  try {
    expect((await installWorkerStatusV1(machine.ports, plist("en"), "en")).action).toBe("installed");
    machine.options.lifeHangs = true;
    const from = machine.calls.length;
    const pending = await installWorkerStatusV1(machine.ports, plist("de"), "de");
    const {lifeMilliseconds, progressMilliseconds} = workerStatusLifecycleV1;
    expect(pending).toMatchObject({action: "consent-pending", loaded: true, identity: {pid: 4242}, episode: {state: "consent-pending", first: true}});
    expect(machine.progress).toHaveLength(Math.ceil(lifeMilliseconds / progressMilliseconds));
    expect(machine.progress[1]).toContain(`${progressMilliseconds / 1000} s of at most ${lifeMilliseconds / 1000} s`);
    const binary = "/Users/worker & co/Library/Application Support/semio/fleet/host/SemioFleetHost.app/Contents/MacOS/SemioFleetHost";
    for (const text of [pending.notice.en, pending.notice.de]) {expect(text).toContain(binary); expect(text).toContain("/Users/worker & co/Documents "); expect(text).toContain("/Users/worker & co/Documents/semio/");}
    expect(pending.notice.en).toContain("Files and Folders"); expect(pending.notice.de).toContain("Dateien und Ordner");
    expect(machine.launchd.running).toBe(true);
    expect(readFileSync(target(machine.ports), "utf8")).toBe(plist("en"));
    expect(machine.calls.slice(from)).not.toContain("drain");
    expect(machine.life).toMatchObject({loaded: true, running: true});
    const again = await installWorkerStatusV1(machine.ports, plist("de"), "de");
    expect(again).toMatchObject({action: "consent-pending", episode: {first: false, sinceMs: pending.episode!.sinceMs}});
    expect(machine.calls.slice(from).filter(call => call === "launchctl bootstrap.life")).toHaveLength(1);
    writeFileSync(machine.life.marker!, "{}"); Object.assign(machine.life, {running: false, exit: 0});
    const taken = await installWorkerStatusV1(machine.ports, plist("de"), "de");
    expect(taken.action).toBe("installed");
    expect(readFileSync(target(machine.ports), "utf8")).toBe(plist("de"));
    expect(machine.calls.slice(from).filter(call => call === "launchctl bootstrap.life")).toHaveLength(1);
    expect(machine.life.loaded).toBe(false);
    expect(existsSync(join(machine.ports.directory, "life"))).toBe(false);
    expect(existsSync(join(machine.ports.directory, "episode.json"))).toBe(false);
  } finally {machine.dispose();}
});

test("a new service that ends without a sign of life fails and leaves the running one alone", async () => {
  const machine = fake();
  try {
    expect((await installWorkerStatusV1(machine.ports, plist("en"), "en")).action).toBe("installed");
    machine.options.lifeExits = true;
    const from = machine.calls.length;
    const failed = await installWorkerStatusV1(machine.ports, plist("de"), "de");
    expect(failed).toMatchObject({action: "failed", identity: {pid: 4242}});
    expect(failed.notice.en).toContain("(failed)"); expect(failed.notice.en).toContain("last exit code=1");
    expect(machine.launchd.running).toBe(true);
    expect(readFileSync(target(machine.ports), "utf8")).toBe(plist("en"));
    expect(machine.calls.slice(from)).not.toContain("drain");
    expect(machine.life.loaded).toBe(false);
  } finally {machine.dispose();}
});

test("a successful change drains the old service only after the new one showed its sign of life", async () => {
  const machine = fake();
  try {
    expect((await installWorkerStatusV1(machine.ports, plist("en"), "en")).action).toBe("installed");
    const from = machine.calls.length;
    expect((await installWorkerStatusV1(machine.ports, plist("de"), "de")).action).toBe("installed");
    const order = machine.calls.slice(from).filter(call => ["launchctl bootstrap.life", "launchctl bootout.life", "drain", "launchctl bootstrap"].includes(call));
    expect(order).toEqual(["launchctl bootstrap.life", "launchctl bootout.life", "drain", "launchctl bootstrap"]);
  } finally {machine.dispose();}
});

test("a cancelled boot after the swap puts the previous service back and running before it rethrows", async () => {
  const machine = fake();
  try {
    expect((await installWorkerStatusV1(machine.ports, plist("en"), "en")).action).toBe("installed");
    machine.options.neverAnswers = true;
    const controller = new AbortController(), interrupted = Error("cancelled");
    const ports: WorkerStatusPortsV1 = {...machine.ports, sleep: async () => {
      if (!controller.signal.aborted) {machine.options.neverAnswers = false; controller.abort(interrupted);}
      controller.signal.throwIfAborted();
    }};
    await expect(installWorkerStatusV1(ports, plist("de"), "de", controller.signal)).rejects.toBe(interrupted);
    expect(readFileSync(target(machine.ports), "utf8")).toBe(plist("en"));
    expect(machine.launchd).toMatchObject({loaded: true, running: true});
    expect(await workerStatusStateV1(machine.ports)).toMatchObject({action: "running"});
    expect((await installWorkerStatusV1(machine.ports, plist("en"), "en")).action).toBe("unchanged");
  } finally {machine.dispose();}
});

test("the script reports a blocked install once and a progress line on every later attempt, and the life verb writes only its own marker", async () => {
  const machine = fake({lifeHangs: true}), worktree = mkdtempSync(join(tmpdir(), "worker-status-script-"));
  try {
    mkdirSync(join(worktree, ".cache", "f"), {recursive: true});
    writeFileSync(join(worktree, ".cache", "f", "machine.json"), JSON.stringify({groupId: "g1"}));
    const {progress: _, ...own} = machine.ports;
    const run = async () => {
      const lines: string[] = [], written: string[] = [];
      const code = await runWorkerStatusScriptV1(["install"], new AbortController().signal, text => {written.push(text);}, line => {lines.push(line);}, {SEMIO_LANGUAGE: "en", SEMIO_WORKSPACE_ROOT: worktree}, {platform: "darwin", ports: own});
      return {code, lines, result: JSON.parse(written.join(""))};
    };
    const first = await run(), second = await run();
    expect([first.code, second.code]).toEqual([1, 1]);
    for (const option of [["--defer-ready"], ["--wait"]]) expect(await runWorkerStatusScriptV1(["install", ...option], new AbortController().signal, () => {}, () => {}, {SEMIO_LANGUAGE: "en", SEMIO_WORKSPACE_ROOT: worktree}, {platform: "darwin", ports: own})).toBe(2);
    expect(first.result.action).toBe("consent-pending");
    expect(first.lines.filter(line => line.startsWith("Waiting for the sign of life"))).toHaveLength(Math.ceil(workerStatusLifecycleV1.lifeMilliseconds / workerStatusLifecycleV1.progressMilliseconds));
    expect(first.lines.filter(line => line.includes("Files and Folders"))).toHaveLength(1);
    expect(second.lines.filter(line => line.includes("Files and Folders"))).toHaveLength(0);
    expect(second.lines.at(-1)).toMatch(/^Still consent-pending since \S+, reported before \/ Weiterhin consent-pending seit \S+, bereits gemeldet$/u);
    const directory = join(worktree, "status"), marker = join(directory, "life", "0f5c8a52-3b1e-4d7a-9c2e-6a1b2c3d4e5f.json");
    mkdirSync(dirname(marker), {recursive: true});
    const life = (args: string[]) => runWorkerStatusScriptV1(["life", ...args], new AbortController().signal, () => {}, () => {}, {SEMIO_WORKER_STATUS_DIR: directory});
    expect(await life([join(directory, "elsewhere.json")])).toBe(2);
    expect(await life([marker, "more"])).toBe(2);
    expect(await life([marker])).toBe(0);
    expect(JSON.parse(readFileSync(marker, "utf8"))).toMatchObject({version: 1, pid: process.pid, implementation: workerStatusImplementationV1()});
  } finally {machine.dispose(); rmSync(worktree, {recursive: true, force: true});}
});
