import { spawn } from "node:child_process";
import { randomUUID } from "node:crypto";
import { join } from "node:path";
import { expect, test } from "bun:test";
import { monitorMountedServer, stopMountedChild, waitMountedCheck } from "./🔍️mounted-cleanup.ts";

test("cleanup shares cancellation and waits for the owned child to exit", async () => {
  const child = spawn("repo", ["tools", "exec", "--light", "bun", "--", "-e", "setInterval(() => {}, 1000)"], { stdio: "ignore" });
  await new Promise<void>((resolve, reject) => { child.once("spawn", resolve); child.once("error", reject); });
  const first = stopMountedChild(child), second = stopMountedChild(child);
  expect(first).toBe(second);
  await first;
  expect(child.exitCode !== null || child.signalCode !== null).toBe(true);
}, 15000);

test("server exit aborts its waiting checker without stopping another child", async () => {
  const start = () => spawn("repo", ["tools", "exec", "--light", "bun", "--", "-e", "setInterval(() => {}, 1000)"], { stdio: "ignore" });
  const server = start(), checker = start(), unrelated = start();
  const monitor = monitorMountedServer(server);
  try {
    await Promise.all([server, checker, unrelated].map(child => new Promise<void>((resolve, reject) => { child.once("spawn", resolve); child.once("error", reject); })));
    const begun = Date.now();
    const waiting = waitMountedCheck(checker, monitor, begun + 30000, new Promise(() => {}));
    const stopping = stopMountedChild(server);
    await expect(waiting).rejects.toThrow("Owned server exited");
    await stopping;
    expect(Date.now() - begun).toBeLessThan(10000);
    expect(checker.exitCode !== null || checker.signalCode !== null).toBe(true);
    expect(unrelated.exitCode === null && unrelated.signalCode === null).toBe(true);
  } finally {
    await Promise.all([server, checker, unrelated].map(stopMountedChild));
  }
}, 20000);

test("server spawn error aborts its waiting checker", async () => {
  const server = spawn("repo", [], { cwd: join(import.meta.dir, "🗑️generated", randomUUID()), stdio: "ignore" });
  const checker = spawn("repo", ["tools", "exec", "--light", "bun", "--", "-e", "setInterval(() => {}, 1000)"], { stdio: "ignore" });
  const monitor = monitorMountedServer(server);
  try {
    await expect(waitMountedCheck(checker, monitor, Date.now() + 30000, new Promise(() => {}))).rejects.toThrow("Owned server error");
    expect(checker.exitCode !== null || checker.signalCode !== null).toBe(true);
  } finally { await stopMountedChild(checker); }
}, 15000);
