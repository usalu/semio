import {expect, test} from "bun:test";
import {mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {runWorkerStatusScriptV1} from "./📜️script.ts";
import type {WorkerStatusPortsV1} from "./🍎️macos/🟦️.ts";
import {workerStatusImplementationV1} from "./🟨️status.mjs";

test("the opt-in CLI reports pending and releases the install call without polling the service", async () => {
  const root = mkdtempSync(join(tmpdir(), "worker-cli-provision-"));
  const runtime = join(root, "rt"), machine = join(root, ".cache", "f");
  const oldRuntime = process.env.XDG_RUNTIME_DIR, oldConfig = process.env.XDG_CONFIG_HOME;
  const config = join(root, "config");
  process.env.XDG_RUNTIME_DIR = runtime; process.env.XDG_CONFIG_HOME = config;
  mkdirSync(runtime); writeFileSync(join(runtime, "bus"), "");
  mkdirSync(machine, {recursive: true}); writeFileSync(join(machine, "machine.json"), JSON.stringify({groupId: "g1"}));
  const calls: string[][] = [], messages: string[] = [], written: string[] = [];
  let started = false, reject = false, answering = false, polls = 0;
  const ports: WorkerStatusPortsV1 = {
    uid: 123, user: "worker", home: root, directory: join(root, "status"),
    run: (_command, args) => {
      calls.push([...args]);
      if (args.includes("--now")) {
        if (reject) return {status: 1, stdout: "", stderr: "refused"};
        started = true;
      }
      return {status: 0, stdout: started ? "LoadState=loaded\nMainPID=42\n" : "", stderr: ""};
    },
    identity: async () => {
      if (started) polls++;
      return answering ? {pid: 42, startedAtMs: 1, implementation: workerStatusImplementationV1(), client: {state: "headless", pid: null, restarts: 0}, draining: false} : undefined;
    },
    drain: async () => false, sleep: async () => {},
  };
  const run = (platform: NodeJS.Platform, ...args: string[]) =>
    runWorkerStatusScriptV1(args, new AbortController().signal, chunk => written.push(chunk), line => messages.push(line),
      {HOME: root, SEMIO_WORKSPACE_ROOT: root, SEMIO_LANGUAGE: "en"}, {platform, ports});
  try {
    expect(await run("win32", "install", "--defer-ready")).toBe(2);
    expect(await run("linux", "install", "--defer-ready", "--defer-ready")).toBe(2);
    expect(await run("linux", "install", "--defer-ready=false")).toBe(2);
    expect(calls).toHaveLength(0);
    expect(await run("linux", "install", "--defer-ready")).toBe(0);
    expect(JSON.parse(written[0]!)).toMatchObject({action: "pending", activation: "pending", identity: null});
    expect(calls).toContainEqual(["--user", "--no-block", "enable", "--now", "semio-fleet-worker-status.service"]);
    expect(polls).toBe(0);
    expect(readFileSync(join(config, "systemd", "user", "semio-fleet-worker-status.service"), "utf8")).toContain("SEMIO_LANGUAGE=en");
    answering = true;
    expect(await run("linux", "install", "--defer-ready")).toBe(0);
    expect(JSON.parse(written[1]!)).toMatchObject({action: "unchanged", activation: "pending", identity: {pid: 42}});
    expect(await run("linux", "install")).toBe(0);
    expect(JSON.parse(written[2]!)).toMatchObject({action: "unchanged"});
    expect(JSON.parse(written[2]!)).not.toHaveProperty("activation");
    answering = false;
    reject = true;
    expect(await run("linux", "install", "--defer-ready")).toBe(1);
    expect(JSON.parse(written[3]!)).toMatchObject({action: "failed", activation: "staged", identity: null});
  } finally {
    if (oldRuntime === undefined) delete process.env.XDG_RUNTIME_DIR; else process.env.XDG_RUNTIME_DIR = oldRuntime;
    if (oldConfig === undefined) delete process.env.XDG_CONFIG_HOME; else process.env.XDG_CONFIG_HOME = oldConfig;
    rmSync(root, {recursive: true, force: true});
  }
});
