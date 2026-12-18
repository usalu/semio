import {expect, test} from "bun:test";
import {runWorkerStatusWindowsV1, type WorkerStatusPortsV1} from "./🪟️windows/🟦️.ts";

const ports = (answer: {status: number; stdout?: string; stderr?: string}, calls: string[][] = []): WorkerStatusPortsV1 => ({uid: 0, user: "worker", home: "C:/h", directory: "C:/h/s", run: (command, args) => {calls.push([command, ...args]); return {status: answer.status, stdout: answer.stdout ?? "", stderr: answer.stderr ?? ""};}, identity: async () => undefined, drain: async () => false, sleep: async () => {}});

test("install runs Install.ps1 for the worktree through PowerShell and maps its exit", async () => {
  const calls: string[][] = [], input = {worktree: "C:/w", directory: "C:/d"};
  const done = await runWorkerStatusWindowsV1("install", ports({status: 0, stdout: "C:/x/SemioWorkerStatus.exe\n"}, calls), input);
  expect(done.action).toBe("installed"); expect(done.loaded).toBe(true); expect(done.label).toBe("semio-fleet-worker-status");
  expect(calls[0]).toEqual(["powershell.exe", "-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File", "C:/d/Install.ps1", "-Worktree", "C:/w"]);
  const failed = await runWorkerStatusWindowsV1("install", ports({status: 1, stderr: "Worker status compilation failed"}), input);
  expect(failed.action).toBe("failed"); expect(failed.notice.en).toContain("compilation failed"); expect(failed.notice.de).toContain("compilation failed");
});

test("status reads the scheduled task and the other commands are refused", async () => {
  const input = {worktree: "C:/w", directory: "C:/d"};
  expect((await runWorkerStatusWindowsV1("status", ports({status: 0, stdout: "Running\r\n"}), input)).action).toBe("running");
  expect((await runWorkerStatusWindowsV1("status", ports({status: 0, stdout: "Ready\r\n"}), input)).action).toBe("stopped");
  expect((await runWorkerStatusWindowsV1("status", ports({status: 1, stderr: "No task"}), input)).loaded).toBe(false);
  for (const command of ["start", "drain", "stop", "rollback"]) expect((await runWorkerStatusWindowsV1(command, ports({status: 0}), input)).action).toBe("refused");
});
