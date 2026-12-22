import {expect, test} from "bun:test";
import {existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname, join} from "node:path";
import {runWorkerStatusWindowsV1, type WorkerStatusPortsV1} from "./🪟️windows/🟦️.ts";
import {workerStatusLifecycleV1} from "./🟨️status.mjs";

const input = {worktree: "C:/w", directory: "C:/d"};
const ports = (answer: {status: number; stdout?: string; stderr?: string}, calls: string[][] = []): WorkerStatusPortsV1 => ({uid: 0, user: "worker", home: "C:/h", directory: "C:/h/s", run: (command, args) => {calls.push([command, ...args]); return {status: answer.status, stdout: answer.stdout ?? "", stderr: answer.stderr ?? ""};}, identity: async () => undefined, drain: async () => false, sleep: async () => {}});

/** 🧫️ A fake Windows account: `Install.ps1 -Stage` answers the plan, `Life.ps1` plays the life task (alive writes the marker, hang keeps running, exit ends with an error), `Install.ps1` swaps the running task. */
const machine = (mode: "alive" | "hang" | "exit", change = true) => {
  const root = mkdtempSync(join(tmpdir(), "worker-windows-")), calls: string[] = [], progress: string[] = [];
  const task = {running: "old" as "old" | "new", life: "Absent"};
  const at = (args: readonly string[], name: string): string | undefined => {const index = args.indexOf(name); return index < 0 ? undefined : args[index + 1];};
  const ports: WorkerStatusPortsV1 = {uid: 0, user: "worker", home: root, directory: join(root, "status"),
    run: (_command, args) => {
      const file = at(args, "-File") ?? "";
      if (file.endsWith("Install.ps1") && args.includes("-Stage")) {calls.push("stage"); return {status: 0, stdout: `compiled\r\n${JSON.stringify({app: "C:/fleet/worker-status/abc/SemioWorkerStatus.exe", change})}\r\n`, stderr: ""};}
      if (file.endsWith("Install.ps1")) {calls.push("swap"); task.running = "new"; return {status: 0, stdout: "C:/fleet/worker-status/SemioWorkerStatus.exe\r\n", stderr: ""};}
      const action = at(args, "-Action");
      calls.push(`life ${action}`);
      if (action === "start") {
        const marker = at(args, "-Marker")!;
        task.life = mode === "hang" ? "Running" : "Ready";
        if (mode === "alive") {mkdirSync(dirname(marker), {recursive: true}); writeFileSync(marker, "{}");}
      }
      if (action === "look") return {status: 0, stdout: task.life === "Absent" ? "State=Absent\r\n" : `State=${task.life}\r\nLastTaskResult=${task.life === "Running" ? 267009 : mode === "exit" ? 1 : 0}\r\n`, stderr: ""};
      if (action === "drop") task.life = "Absent";
      return {status: 0, stdout: "", stderr: ""};
    },
    identity: async () => undefined, drain: async () => false, sleep: async () => {}, progress: text => {progress.push(text.en);}};
  return {ports, calls, progress, task, root, dispose: () => rmSync(root, {recursive: true, force: true})};
};

test("a changed program replaces the running task only after the life task showed its sign of life", async () => {
  const fake = machine("alive");
  try {
    const done = await runWorkerStatusWindowsV1("install", fake.ports, input);
    expect(done).toMatchObject({action: "installed", loaded: true, label: "semio-fleet-worker-status"});
    expect(fake.calls.filter(call => call !== "life look")).toEqual(["stage", "life start", "life drop", "swap"]);
    expect(fake.task).toEqual({running: "new", life: "Absent"});
    expect(existsSync(join(fake.ports.directory, "life"))).toBe(false);
  } finally {fake.dispose();}
  const same = machine("alive", false);
  try {
    expect((await runWorkerStatusWindowsV1("install", same.ports, input)).action).toBe("unchanged");
    expect(same.calls).toEqual(["stage", "swap"]);
  } finally {same.dispose();}
});

test("a life task that keeps running silent is start-hung once per episode and the running task stays; one that ends without its marker fails", async () => {
  const fake = machine("hang");
  try {
    const first = await runWorkerStatusWindowsV1("install", fake.ports, input);
    expect(first).toMatchObject({action: "start-hung", episode: {state: "start-hung", first: true}});
    expect(first.notice.en).toContain("semio-fleet-worker-status-life"); expect(first.notice.de).toContain("ohne Lebenszeichen");
    expect(fake.progress).toHaveLength(Math.ceil(workerStatusLifecycleV1.lifeMilliseconds / workerStatusLifecycleV1.progressMilliseconds));
    expect(fake.calls).not.toContain("swap"); expect(fake.task).toEqual({running: "old", life: "Absent"});
    expect((await runWorkerStatusWindowsV1("install", fake.ports, input)).episode).toMatchObject({first: false, sinceMs: first.episode!.sinceMs});
  } finally {fake.dispose();}
  const ended = machine("exit");
  try {
    const failed = await runWorkerStatusWindowsV1("install", ended.ports, input);
    expect(failed.action).toBe("failed"); expect(failed.notice.en).toContain("(failed)"); expect(failed.notice.en).toContain("LastTaskResult=1");
    expect(ended.calls).not.toContain("swap"); expect(ended.task.running).toBe("old");
  } finally {ended.dispose();}
});

test("cancelling while the life task runs drops it and never swaps the running task", async () => {
  const fake = machine("hang"), controller = new AbortController(), interrupted = Error("cancelled");
  try {
    const ports: WorkerStatusPortsV1 = {...fake.ports, sleep: async () => {controller.abort(interrupted); controller.signal.throwIfAborted();}};
    await expect(runWorkerStatusWindowsV1("install", ports, input, controller.signal)).rejects.toBe(interrupted);
    expect(fake.calls.at(-1)).toBe("life drop"); expect(fake.calls).not.toContain("swap"); expect(fake.task).toEqual({running: "old", life: "Absent"});
  } finally {fake.dispose();}
});

test("a stage or swap that fails is reported with its output", async () => {
  const failed = await runWorkerStatusWindowsV1("install", ports({status: 1, stderr: "Worker status compilation failed"}), input);
  expect(failed.action).toBe("failed"); expect(failed.notice.en).toContain("compilation failed"); expect(failed.notice.de).toContain("compilation failed");
  const calls: string[][] = [];
  await runWorkerStatusWindowsV1("install", ports({status: 0, stdout: "not json"}, calls), input);
  expect(calls[0]).toEqual(["powershell.exe", "-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File", "C:/d/Install.ps1", "-Worktree", "C:/w", "-Stage"]);
});

test("status reads the scheduled task and the other commands are refused", async () => {
  expect((await runWorkerStatusWindowsV1("status", ports({status: 0, stdout: "Running\r\n"}), input)).action).toBe("running");
  expect((await runWorkerStatusWindowsV1("status", ports({status: 0, stdout: "Ready\r\n"}), input)).action).toBe("stopped");
  expect((await runWorkerStatusWindowsV1("status", ports({status: 1, stderr: "No task"}), input)).loaded).toBe(false);
  for (const command of ["start", "drain", "stop", "rollback"]) expect((await runWorkerStatusWindowsV1(command, ports({status: 0}), input)).action).toBe("refused");
});
