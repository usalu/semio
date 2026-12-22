import {expect, test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {drainWorkerStatusV1, installWorkerStatusV1, renderWorkerStatusAgentV1, rollbackWorkerStatusV1, startWorkerStatusV1, stopWorkerStatusV1, workerStatusStateV1, type WorkerStatusPortsV1} from "./🐧️linux/🟦️.ts";
import {workerStatusImplementationV1, workerStatusLifecycleV1} from "./🟨️status.mjs";

const LIFE = "semio-fleet-worker-status-life.service";
const unitOf = (name: string): string => `[Unit]\nDescription=${name}\n\n[Service]\nExecStart=/usr/local/bin/repo ./📜️script.ts serve\nRestart=always\nRestartSec=2\n\n[Install]\nWantedBy=default.target\n`;
type Life = {mode: "alive" | "hang" | "exit"; loaded: boolean; active: boolean; exited: boolean; calls: string[]};
/** 🧫️ Plays the life unit for a fake systemd: `start` reads the marker from the unit file and writes it (alive), keeps running (hang) or ends without it (exit); `show` answers its state. */
const lifeOf = (life: Life, config: () => string, args: readonly string[]): {status: number; stdout: string; stderr: string} | undefined => {
  if (!args.includes(LIFE)) return undefined;
  const verb = args.find(arg => ["start", "stop", "show", "reset-failed"].includes(arg))!;
  life.calls.push(verb);
  if (verb === "start") {
    const marker = /life "((?:[^"\\]|\\.)*)"/u.exec(readFileSync(join(config(), "systemd", "user", LIFE), "utf8"))![1]!.replace(/\\(.)/gu, "$1").replaceAll("%%", "%").replaceAll("$$", "$");
    Object.assign(life, {loaded: true, active: life.mode === "hang", exited: life.mode !== "hang"});
    if (life.mode === "alive") {mkdirSync(join(marker, ".."), {recursive: true}); writeFileSync(marker, "{}");}
  }
  if (verb === "stop") Object.assign(life, {active: false});
  if (verb === "show") return {status: 0, stdout: `LoadState=${life.loaded ? "loaded" : "not-found"}\nActiveState=${life.active ? "active" : "inactive"}\nExecMainExitTimestampMonotonic=${life.exited ? 1234 : 0}\n`, stderr: ""};
  return {status: 0, stdout: "", stderr: ""};
};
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
  const life: Life = {mode: "alive", loaded: false, active: false, exited: false, calls: []};
  const ports: WorkerStatusPortsV1 = {uid: 123, user: "worker", home: root, directory: join(root, "status"),
    run: (_command, args) => {
      const probed = lifeOf(life, () => join(root, ".config"), args);
      if (probed !== undefined) return probed;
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
    expect((await installWorkerStatusV1(ports, unitOf("first"), "en")).action).toBe("installed");
    expect((await installWorkerStatusV1(ports, unitOf("first"), "en")).action).toBe("unchanged");
    outdated = true;
    expect((await installWorkerStatusV1(ports, unitOf("first"), "en")).action).toBe("started");
    expect((await drainWorkerStatusV1(ports)).action).toBe("drained");
    expect((await startWorkerStatusV1(ports)).action).toBe("started");
    expect((await installWorkerStatusV1(ports, unitOf("second"), "en")).action).toBe("installed");
    expect((await stopWorkerStatusV1(ports)).action).toBe("stopped");
    expect((await installWorkerStatusV1(ports, unitOf("second"), "en")).action).toBe("started");
    holdDrain = true; expect((await stopWorkerStatusV1(ports)).action).toBe("failed"); holdDrain = false;
    fail = true; expect((await rollbackWorkerStatusV1(ports)).action).toBe("failed"); expect(readFileSync(target, "utf8")).toBe(unitOf("second")); fail = false;
    startOlder = true;
    expect((await rollbackWorkerStatusV1(ports)).action).toBe("rolled-back"); expect(readFileSync(target, "utf8")).toBe(unitOf("first"));
    startOlder = false;
    expect((await rollbackWorkerStatusV1(ports)).action).toBe("rolled-back"); expect(readFileSync(target, "utf8")).toBe(unitOf("second"));
    expect((await stopWorkerStatusV1(ports)).action).toBe("stopped");
    fail = true; expect((await installWorkerStatusV1(ports, unitOf("broken"), "en")).action).toBe("restored"); expect(readFileSync(target, "utf8")).toBe(unitOf("second"));
    rmSync(target); expect((await installWorkerStatusV1(ports, unitOf("broken"), "en")).action).toBe("failed"); expect(existsSync(target)).toBe(false);
  } finally {if (old === undefined) delete process.env.XDG_RUNTIME_DIR; else process.env.XDG_RUNTIME_DIR = old; rmSync(root, {recursive: true, force: true});}
});

/** 🧪️ A fake systemd user manager with an old service that answers, a life unit and a clock that counts sleeps. */
const machine = (mode: Life["mode"]) => {
  const root = mkdtempSync(join(tmpdir(), "worker-linux-life-")), runtime = join(root, "run"), config = join(root, "config"), prior = {runtime: process.env.XDG_RUNTIME_DIR, config: process.env.XDG_CONFIG_HOME};
  mkdirSync(runtime); writeFileSync(join(runtime, "bus"), ""); process.env.XDG_RUNTIME_DIR = runtime; process.env.XDG_CONFIG_HOME = config;
  const target = join(config, "systemd", "user", "semio-fleet-worker-status.service"), calls: string[] = [], progress: string[] = [];
  mkdirSync(join(target, ".."), {recursive: true}); writeFileSync(target, unitOf("old"));
  const state = {running: true, startedAtMs: 1, answers: true}, life: Life = {mode, loaded: false, active: false, exited: false, calls: []};
  const ports: WorkerStatusPortsV1 = {uid: 123, user: "worker", home: root, directory: join(root, "status"),
    run: (_command, args) => {
      const probed = lifeOf(life, () => config, args);
      if (probed !== undefined) {calls.push(`life ${life.calls.at(-1)}`); return probed;}
      const verb = args.find(arg => ["stop", "enable", "start", "daemon-reload", "is-enabled", "show", "disable", "enable-linger", "show-environment"].includes(arg)) ?? args.join(" ");
      calls.push(verb);
      if (verb === "stop") state.running = false;
      if ((verb === "enable" || verb === "start") && !state.running) {state.running = true; state.startedAtMs = Date.now();}
      return {status: 0, stdout: `LoadState=loaded\nMainPID=${state.running ? 42 : 0}\n`, stderr: ""};
    },
    identity: async () => state.running && state.answers ? {pid: 42, startedAtMs: state.startedAtMs, implementation: workerStatusImplementationV1(), client: {state: "headless", pid: null, restarts: 0}, draining: false} : undefined,
    drain: async () => {calls.push("drain"); const was = state.running; state.running = false; return was;},
    sleep: async () => {}, progress: text => {progress.push(text.en);}};
  return {ports, calls, progress, state, life, target, config, dispose: () => {
    if (prior.runtime === undefined) delete process.env.XDG_RUNTIME_DIR; else process.env.XDG_RUNTIME_DIR = prior.runtime;
    if (prior.config === undefined) delete process.env.XDG_CONFIG_HOME; else process.env.XDG_CONFIG_HOME = prior.config;
    rmSync(root, {recursive: true, force: true});
  }};
};

test("a changed unit drains the old service only after the life unit showed its sign of life, and the life unit is gone afterwards", async () => {
  const fake = machine("alive");
  try {
    expect((await installWorkerStatusV1(fake.ports, unitOf("new"), "en")).action).toBe("installed");
    const order = fake.calls.filter(call => ["life start", "life stop", "drain", "stop", "enable"].includes(call));
    expect(order.slice(0, 3)).toEqual(["life start", "life stop", "drain"]);
    expect(order.indexOf("enable")).toBeGreaterThan(order.indexOf("drain"));
    expect(readFileSync(fake.target, "utf8")).toBe(unitOf("new"));
    expect(existsSync(join(fake.config, "systemd", "user", LIFE))).toBe(false);
    expect(existsSync(join(fake.ports.directory, "life"))).toBe(false);
  } finally {fake.dispose();}
});

test("a life unit that keeps running silent is start-hung once per episode, is stopped, and the old service keeps running untouched", async () => {
  const fake = machine("hang");
  try {
    const first = await installWorkerStatusV1(fake.ports, unitOf("new"), "en");
    expect(first).toMatchObject({action: "start-hung", identity: {pid: 42}, episode: {state: "start-hung", first: true}});
    expect(first.notice.en).toContain(LIFE); expect(first.notice.de).toContain("ohne Lebenszeichen");
    expect(fake.progress).toHaveLength(Math.ceil(workerStatusLifecycleV1.lifeMilliseconds / workerStatusLifecycleV1.progressMilliseconds));
    expect(fake.calls).not.toContain("drain"); expect(fake.calls).not.toContain("stop");
    expect(fake.state.running).toBe(true); expect(readFileSync(fake.target, "utf8")).toBe(unitOf("old"));
    expect(fake.life.calls).toContain("stop"); expect(existsSync(join(fake.config, "systemd", "user", LIFE))).toBe(false);
    expect((await installWorkerStatusV1(fake.ports, unitOf("new"), "en")).episode).toMatchObject({state: "start-hung", first: false, sinceMs: first.episode!.sinceMs});
    fake.life.mode = "alive";
    expect((await installWorkerStatusV1(fake.ports, unitOf("new"), "en")).action).toBe("installed");
    expect(existsSync(join(fake.ports.directory, "episode.json"))).toBe(false);
  } finally {fake.dispose();}
});

test("a life unit that ends without its marker fails and keeps the old service", async () => {
  const fake = machine("exit");
  try {
    const outcome = await installWorkerStatusV1(fake.ports, unitOf("new"), "en");
    expect(outcome).toMatchObject({action: "failed", identity: {pid: 42}});
    expect(outcome.notice.en).toContain("(failed)");
    expect(fake.calls).not.toContain("drain"); expect(fake.state.running).toBe(true); expect(readFileSync(fake.target, "utf8")).toBe(unitOf("old"));
  } finally {fake.dispose();}
});

test("cancelling while the life unit runs drops it and leaves the old service; cancelling the start after the swap restores the old unit", async () => {
  const waiting = machine("hang"), interrupted = Error("cancelled");
  try {
    const controller = new AbortController();
    const ports: WorkerStatusPortsV1 = {...waiting.ports, sleep: async () => {controller.abort(interrupted); controller.signal.throwIfAborted();}};
    await expect(installWorkerStatusV1(ports, unitOf("new"), "en", controller.signal)).rejects.toBe(interrupted);
    expect(waiting.calls).not.toContain("drain"); expect(waiting.state.running).toBe(true); expect(readFileSync(waiting.target, "utf8")).toBe(unitOf("old"));
    expect(waiting.life.calls).toContain("stop"); expect(existsSync(join(waiting.config, "systemd", "user", LIFE))).toBe(false);
  } finally {waiting.dispose();}
  const swapping = machine("alive");
  try {
    const controller = new AbortController();
    swapping.state.answers = false;
    const ports: WorkerStatusPortsV1 = {...swapping.ports, sleep: async () => {if (!controller.signal.aborted) {swapping.state.answers = true; controller.abort(interrupted);} controller.signal.throwIfAborted();}};
    await expect(installWorkerStatusV1(ports, unitOf("new"), "en", controller.signal)).rejects.toBe(interrupted);
    expect(readFileSync(swapping.target, "utf8")).toBe(unitOf("old"));
    expect(swapping.state.running).toBe(true);
    expect(swapping.calls.lastIndexOf("start")).toBeGreaterThan(swapping.calls.indexOf("drain"));
  } finally {swapping.dispose();}
});
