import {expect, test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {drainWorkerStatusV1, installWorkerStatusV1, renderWorkerStatusAgentV1, rollbackWorkerStatusV1, startWorkerStatusV1, stopWorkerStatusV1, workerStatusStateV1, type WorkerStatusPortsV1} from "./🐧️linux/🟦️.ts";
import {workerStatusImplementationV1} from "./🟨️status.mjs";
import {readTopologyV1} from "../🗺️topology/🟦️.ts";

test("the user unit carries the worktree and language and is checked with systemd when permitted", () => {
  const root = mkdtempSync(join(tmpdir(), "worker-unit-")), path = join(root, "semio-fleet-worker-status.service");
  try {
    const unit = renderWorkerStatusAgentV1(readTopologyV1(), "g1", {home: root, user: "worker", worktree: root, language: "de"});
    expect(unit).toContain(`SEMIO_WORKSPACE_ROOT=${root}`); expect(unit).toContain("SEMIO_LANGUAGE=de"); expect(unit).toContain('Environment="SEMIO_HOST_CAPACITY=off"'); expect(unit).toContain("Restart=always"); expect(unit).toContain("StartLimitIntervalSec=0");
    writeFileSync(path, unit.replace("/usr/local/bin/repo", "/bin/true"));
    const verified = spawnSync("systemd-analyze", ["verify", path], {encoding: "utf8"});
    if (!verified.error && !verified.stderr.includes("Operation not permitted")) expect(verified.status).toBe(0);
  } finally {rmSync(root, {recursive: true, force: true});}
});

test("status reports an inaccessible user manager without changing linger", async () => {
  const root = mkdtempSync(join(tmpdir(), "worker-bus-")), old = process.env.XDG_RUNTIME_DIR, calls: string[] = [];
  writeFileSync(join(root, "bus"), ""); process.env.XDG_RUNTIME_DIR = root;
  const ports: WorkerStatusPortsV1 = {uid: 123, user: "worker", home: root, directory: root, run: command => {calls.push(command); return {status: 1, stdout: "", stderr: "Operation not permitted"};}, identity: async () => undefined, drain: async () => false, sleep: async () => {}};
  try {expect((await workerStatusStateV1(ports)).action).toBe("failed"); expect(calls).not.toContain("loginctl");}
  finally {if (old === undefined) delete process.env.XDG_RUNTIME_DIR; else process.env.XDG_RUNTIME_DIR = old; rmSync(root, {recursive: true, force: true});}
});

test("Linux lifecycle installs, drains, starts, swaps units and restores failed installs", async () => {
  const root = mkdtempSync(join(tmpdir(), "worker-linux-")), old = process.env.XDG_RUNTIME_DIR, runtime = join(root, "run");
  mkdirSync(runtime); writeFileSync(join(runtime, "bus"), ""); process.env.XDG_RUNTIME_DIR = runtime;
  let running = false, startedAtMs = 0, fail = false, outdated = false, holdDrain = false, startOlder = false;
  const ports: WorkerStatusPortsV1 = {uid: 123, user: "worker", home: root, directory: join(root, "status"),
    run: (_command, args) => {
      if (args.includes("stop")) {expect(holdDrain).toBe(false); running = false;}
      if (args.includes("--now") && !running) {running = !fail; outdated = startOlder; startedAtMs = Date.now();}
      if (args.includes("start") && !running) {running = true; startedAtMs = Date.now();}
      return {status: 0, stdout: `LoadState=loaded\nMainPID=${running ? 42 : 0}\n`, stderr: ""};
    },
    identity: async () => running ? {pid: 42, startedAtMs, implementation: outdated ? "old-implementation" : workerStatusImplementationV1(), client: {state: "headless", pid: null, restarts: 0}, draining: false} : undefined,
    drain: async () => {const was = running; if (!holdDrain) running = false; return was;}, sleep: async () => {}};
  const target = join(root, ".config", "systemd", "user", "semio-fleet-worker-status.service");
  try {
    expect((await rollbackWorkerStatusV1(ports)).action).toBe("refused");
    expect((await installWorkerStatusV1(ports, "first", "en")).action).toBe("installed");
    expect((await installWorkerStatusV1(ports, "first", "en")).action).toBe("unchanged");
    outdated = true;
    expect((await installWorkerStatusV1(ports, "first", "en")).action).toBe("started");
    expect((await drainWorkerStatusV1(ports)).action).toBe("drained");
    expect((await startWorkerStatusV1(ports)).action).toBe("started");
    expect((await installWorkerStatusV1(ports, "second", "en")).action).toBe("installed");
    expect((await stopWorkerStatusV1(ports)).action).toBe("stopped");
    expect((await installWorkerStatusV1(ports, "second", "en")).action).toBe("started");
    holdDrain = true; expect((await stopWorkerStatusV1(ports)).action).toBe("failed"); holdDrain = false;
    fail = true; expect((await rollbackWorkerStatusV1(ports)).action).toBe("failed"); expect(readFileSync(target, "utf8")).toBe("second"); fail = false;
    startOlder = true;
    expect((await rollbackWorkerStatusV1(ports)).action).toBe("rolled-back"); expect(readFileSync(target, "utf8")).toBe("first");
    startOlder = false;
    expect((await rollbackWorkerStatusV1(ports)).action).toBe("rolled-back"); expect(readFileSync(target, "utf8")).toBe("second");
    expect((await stopWorkerStatusV1(ports)).action).toBe("stopped");
    fail = true; expect((await installWorkerStatusV1(ports, "broken", "en")).action).toBe("restored"); expect(readFileSync(target, "utf8")).toBe("second");
    rmSync(target); expect((await installWorkerStatusV1(ports, "broken", "en")).action).toBe("failed"); expect(existsSync(target)).toBe(false);
  } finally {if (old === undefined) delete process.env.XDG_RUNTIME_DIR; else process.env.XDG_RUNTIME_DIR = old; rmSync(root, {recursive: true, force: true});}
});

test("deferred systemd provisioning requests a non-blocking launch and leaves the unit installed", async () => {
  const root = mkdtempSync(join(tmpdir(), "worker-linux-defer-"));
  const runtime = join(root, "run"), priorRuntime = process.env.XDG_RUNTIME_DIR, priorConfig = process.env.XDG_CONFIG_HOME;
  mkdirSync(runtime); writeFileSync(join(runtime, "bus"), "");
  process.env.XDG_RUNTIME_DIR = runtime; process.env.XDG_CONFIG_HOME = join(root, "config");
  let launched = false, probesAfterLaunch = 0, rejectLaunch = false;
  const calls: string[][] = [];
  const ports: WorkerStatusPortsV1 = {
    uid: 123, user: "worker", home: root, directory: join(root, "status"),
    run: (_command, args) => {
      calls.push([...args]);
      if (args.includes("--now") && rejectLaunch) return {status: 1, stdout: "", stderr: "refused"};
      if (args.includes("--now")) launched = true;
      return {status: 0, stdout: launched ? "LoadState=loaded\nMainPID=42\n" : "", stderr: ""};
    },
    identity: async () => {
      if (launched) probesAfterLaunch++;
      return undefined;
    },
    drain: async () => false,
    sleep: async () => {},
  };
  try {
    const outcome = await installWorkerStatusV1(ports, "test unit", "en", "defer");
    expect(outcome).toMatchObject({action: "pending", loaded: true, identity: null});
    expect(readFileSync(join(root, "config", "systemd", "user", "semio-fleet-worker-status.service"), "utf8")).toBe("test unit");
    expect(probesAfterLaunch).toBe(0);
    expect(calls.filter(args => args.includes("--now"))).toEqual([["--user", "--no-block", "enable", "--now", "semio-fleet-worker-status.service"]]);
    expect(calls.some(args => args.includes("stop") || args.includes("disable"))).toBe(false);
    rejectLaunch = true;
    const refused = await installWorkerStatusV1(ports, "test unit", "en", "defer");
    expect(refused).toMatchObject({action: "failed", identity: null});
    expect(calls.some(args => args.includes("stop") || args.includes("disable"))).toBe(false);
  } finally {
    if (priorRuntime === undefined) delete process.env.XDG_RUNTIME_DIR; else process.env.XDG_RUNTIME_DIR = priorRuntime;
    if (priorConfig === undefined) delete process.env.XDG_CONFIG_HOME; else process.env.XDG_CONFIG_HOME = priorConfig;
    rmSync(root, {recursive: true, force: true});
  }
});
