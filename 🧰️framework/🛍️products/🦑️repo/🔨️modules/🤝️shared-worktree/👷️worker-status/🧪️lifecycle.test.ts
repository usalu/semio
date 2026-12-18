import {expect, test} from "bun:test";
import {spawnSync} from "node:child_process";
import {chmodSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname, join} from "node:path";
import {readTopologyV1} from "../🗺️topology/🟦️.ts";
import {drainWorkerStatusV1, installWorkerStatusV1, renderWorkerStatusAgentV1, rollbackWorkerStatusV1, startWorkerStatusV1, stopWorkerStatusV1, workerStatusStateV1, type WorkerStatusPortsV1} from "./🍎️macos/🟦️.ts";
import {workerStatusImplementationV1} from "./🟨️status.mjs";

type Fake = {ports: WorkerStatusPortsV1; calls: string[]; launchd: {loaded: boolean; running: boolean; startedAtMs: number}; options: {buildFails?: boolean; selfTestFails?: boolean; neverAnswers?: boolean; staleAnswers?: boolean}; dispose: () => void};

const fake = (options: Fake["options"] = {}): Fake => {
  const root = mkdtempSync(join(tmpdir(), "worker-status-lifecycle-")), calls: string[] = [], launchd = {loaded: false, running: false, startedAtMs: 0};
  const run: WorkerStatusPortsV1["run"] = (command, args) => {
    calls.push(`${command} ${args[0] ?? ""}`);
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
    if (command === "launchctl") {
      if (args[0] === "print") return launchd.loaded ? {status: 0, stdout: launchd.running ? "\tstate = running\n\tpid = 4242\n" : "\tstate = not running\n", stderr: ""} : {status: 113, stdout: "", stderr: "Could not find service"};
      if (args[0] === "bootstrap") {launchd.loaded = true; launchd.running = true; launchd.startedAtMs = Date.now(); return {status: 0, stdout: "", stderr: ""};}
      if (args[0] === "kickstart") {if (!launchd.running && launchd.loaded) launchd.startedAtMs = Date.now(); launchd.running = launchd.loaded; return {status: launchd.loaded ? 0 : 113, stdout: "", stderr: ""};}
      if (args[0] === "bootout") {launchd.loaded = false; launchd.running = false; return {status: 0, stdout: "", stderr: ""};}
    }
    const out = spawnSync(command, [...args], {encoding: "utf8"});
    return {status: out.status ?? 1, stdout: out.stdout ?? "", stderr: out.stderr ?? ""};
  };
  const ports: WorkerStatusPortsV1 = {uid: 501, user: "worker", home: join(root, "home"), directory: join(root, "home", "status"), run,
    identity: async () => launchd.running && !options.neverAnswers ? {pid: 4242, startedAtMs: options.staleAnswers ? 0 : launchd.startedAtMs, implementation: workerStatusImplementationV1(), client: {state: "running", pid: 4343, restarts: 0}, draining: false} : undefined,
    drain: async () => {if (!launchd.running) return false; launchd.running = false; return true;},
    sleep: async () => {}};
  return {ports, calls, launchd, options, dispose: () => rmSync(root, {recursive: true, force: true})};
};

const plist = (language: "en" | "de", home = "/Users/worker & co") => renderWorkerStatusAgentV1(readTopologyV1(), "g1", {home, user: "worker", worktree: `${home}/Documents/semio`, language});
const target = (ports: WorkerStatusPortsV1) => join(ports.home, "Library", "LaunchAgents", "tech.semio.fleet.worker-status.plist");

test("the rendered agent is a valid property list of the graphical session that restarts only after a failure and carries the language", () => {
  const text = plist("de");
  const lint = spawnSync("plutil", ["-lint", "-"], {input: text, encoding: "utf8"});
  if (lint.error === undefined) expect(lint.stdout).toContain("OK");
  expect(text).toContain("<key>LimitLoadToSessionType</key><array><string>Aqua</string></array>");
  expect(text).toContain("<key>KeepAlive</key><dict><key>SuccessfulExit</key><false/></dict>");
  expect(text).toContain("<key>SEMIO_LANGUAGE</key><string>de</string>");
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

test("a service that does not answer after install is replaced by the previous one, or removed when there is none", async () => {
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
    expect(existsSync(target(fresh.ports))).toBe(false);
    expect(fresh.launchd.loaded).toBe(false);
  } finally {fresh.dispose();}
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
