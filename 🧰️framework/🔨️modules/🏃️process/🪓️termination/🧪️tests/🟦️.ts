import { ownedKillRecordLineV1, sendRecordedSignalV1, TERMINATION_POLICY_V1, terminateOwnedChildTree, terminateOwnedChildTreeGracefullyV1 } from "../🟦️.ts";
/** 🪓️ Process-tree termination law: [[terminateOwnedChildTree]] leaves no descendant of a spawned child alive,
 * exactly like the third-party `tree-kill`, while a root-only kill orphans every descendant, and an exited child is
 * never signalled again (its pid may already belong to someone else). POSIX descendants are cross-checked with `pgrep`.
 * @see ../🧫️fixtures/🔣️.json */
import { describe, expect, test } from "bun:test";
import { spawn, spawnSync, type ChildProcess } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { killSenderV1, recordKillV1 } from "../../🎛️owned-execution/🪦️death-note/🟦️.ts";

import treeKill from "tree-kill";


type Terminator = "terminateOwnedChildTree" | "terminateOwnedChildTreeGracefullyV1" | "tree-kill" | "child.kill";
type Fixture = Readonly<{
  tree: Readonly<{ depth: number; breadth: number }>;
  spawnDeadlineMs: number;
  settleDeadlineMs: number;
  cases: readonly Readonly<{ id: string; terminator: Terminator; survivors: number }>[];
  records: readonly Readonly<{ pid: number; signal: "SIGTERM" | "SIGKILL"; killer: number; label: string; reason: string; startMs?: number; killerStartMs?: number }>[];
}>;

const ownerRoot = resolve(import.meta.dir, "..");
const fixture = JSON.parse(readFileSync(join(ownerRoot, "🧪️tests/🧫️fixtures/🔣️.json"), "utf8")) as Fixture;
const SPAWNER = `const { spawn } = require("node:child_process");
const { appendFileSync } = require("node:fs");
const [depth, breadth, pidFile] = process.argv.slice(2);
appendFileSync(pidFile, process.pid + "\\n");
for (let index = 0; Number(depth) > 0 && index < Number(breadth); index++) spawn(process.execPath, [process.argv[1], String(Number(depth) - 1), breadth, pidFile], { stdio: "ignore" });
setInterval(() => {}, 1 << 30);
`;

function treeSize({ depth, breadth }: Fixture["tree"]): number {
  let size = 0;
  for (let level = 0; level <= depth; level++) size += breadth ** level;
  return size;
}

function alive(pid: number): boolean {
  try {
    process.kill(pid, 0);
  } catch {
    return false;
  }
  if (process.platform === "win32") return true;
  const state = spawnSync("ps", ["-o", "stat=", "-p", String(pid)], { encoding: "utf8" });
  return state.status === 0 && !state.stdout.trim().startsWith("Z");
}

function pgrepDescendants(root: number): number[] {
  const found: number[] = [];
  for (const frontier = [root]; frontier.length > 0;) {
    const parent = frontier.pop()!;
    const children = spawnSync("pgrep", ["-P", String(parent)], { encoding: "utf8" }).stdout.split("\n").filter(Boolean).map(Number);
    found.push(...children);
    frontier.push(...children);
  }
  return found.sort((left, right) => left - right);
}

async function until(predicate: () => boolean, deadlineMs: number): Promise<boolean> {
  const deadline = Date.now() + deadlineMs;
  while (!predicate()) {
    if (Date.now() > deadline) return false;
    await Bun.sleep(50);
  }
  return true;
}

async function spawnTree(root: string, id: string): Promise<Readonly<{ child: ChildProcess; pids: readonly number[]; exited: Promise<void> }>> {
  const script = join(root, "spawner.cjs"), pidFile = join(root, `${id}.pids`);
  if (!existsSync(script)) writeFileSync(script, SPAWNER);
  writeFileSync(pidFile, "");
  const child = spawn(process.execPath, [script, String(fixture.tree.depth), String(fixture.tree.breadth), pidFile], { stdio: "ignore" });
  const exited = new Promise<void>((accept) => child.once("exit", () => accept()));
  const read = (): number[] => readFileSync(pidFile, "utf8").split("\n").filter(Boolean).map(Number);
  expect(await until(() => read().length === treeSize(fixture.tree), fixture.spawnDeadlineMs)).toBe(true);
  return { child, pids: read(), exited };
}

async function terminate(terminator: Terminator, child: ChildProcess): Promise<void> {
  if (terminator === "terminateOwnedChildTree") terminateOwnedChildTree(child);
  else if (terminator === "terminateOwnedChildTreeGracefullyV1") await terminateOwnedChildTreeGracefullyV1(child);
  else if (terminator === "child.kill") child.kill("SIGKILL");
  else await new Promise<void>((accept, reject) => treeKill(child.pid!, "SIGKILL", (error) => (error ? reject(error) : accept())));
}

describe("process-tree termination", () => {
  

  for (const law of fixture.cases) {
    test(`${law.id}: ${law.terminator} leaves ${law.survivors} descendants alive`, async () => {
      const root = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!, "process-tree-"));
      let pids: readonly number[] = [];
      try {
        const tree = await spawnTree(root, law.id);
        pids = tree.pids;
        const descendants = pids.filter((pid) => pid !== tree.child.pid).sort((left, right) => left - right);
        if (process.platform !== "win32") expect(pgrepDescendants(tree.child.pid!)).toEqual(descendants);
        await terminate(law.terminator, tree.child);
        await tree.exited;
        await until(() => descendants.filter(alive).length === law.survivors, fixture.settleDeadlineMs);
        expect(descendants.filter(alive).length).toBe(law.survivors);
        expect(alive(tree.child.pid!)).toBe(false);
      } finally {
        for (const pid of pids) if (alive(pid)) process.kill(pid, "SIGKILL");
        rmSync(root, { recursive: true, force: true });
      }
    }, fixture.spawnDeadlineMs + fixture.settleDeadlineMs + 5_000);
  }

  test("the declared grace asks first: a polite tree gets SIGTERM only, a tree that ignores SIGTERM is killed after the grace, and every signal is recorded in both languages", async () => {
    const root = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!, "process-tree-"));
    expect(TERMINATION_POLICY_V1.graceMilliseconds).toBe(5000);
    const seen: string[] = [], children: ChildProcess[] = [];
    try {
      const polite = spawn("sh", ["-c", "sleep 300 & wait"], { stdio: "ignore", detached: true }), stubborn = spawn("sh", ["-c", 'trap "" TERM; while :; do sleep 1; done'], { stdio: "ignore", detached: true });
      children.push(polite, stubborn);
      await Bun.sleep(400);
      const record = (row: Readonly<{ pid: number }>, signal: string): void => { seen.push(`${row.pid}:${signal}`); };
      await terminateOwnedChildTreeGracefullyV1(polite, { record, graceMilliseconds: 3000 });
      expect(seen.filter((entry) => entry.endsWith(":SIGKILL")), "nothing that ends by itself is killed").toEqual([]);
      expect(seen.some((entry) => entry === `${polite.pid}:SIGTERM`)).toBe(true);
      const before = Date.now();
      await terminateOwnedChildTreeGracefullyV1(stubborn, { record, graceMilliseconds: 800 });
      expect(Date.now() - before, "the grace is waited for").toBeGreaterThanOrEqual(700);
      expect(seen.filter((entry) => entry.startsWith(`${stubborn.pid}:`)).slice(0, 2)).toEqual([`${stubborn.pid}:SIGTERM`, `${stubborn.pid}:SIGKILL`]);
      expect(await until(() => !alive(stubborn.pid!) && !alive(polite.pid!), fixture.settleDeadlineMs)).toBe(true);
    } finally {
      for (const child of children) try { process.kill(-child.pid!, "SIGKILL"); } catch {}
      rmSync(root, { recursive: true, force: true });
    }
  }, 30_000);

  test("the kill record names victim, signal, killer, command and reason in English and German, as the Python oracle derives it", () => {
    for (const row of fixture.records) {
      const line = ownedKillRecordLineV1(row);
      expect(line.includes("Victim created at "), "identity only when both creation times are known").toBe(row.startMs !== undefined && row.killerStartMs !== undefined);
      if (row.startMs !== undefined && row.killerStartMs !== undefined) expect(line).toContain(`Victim created at ${row.startMs}, sender created at ${row.killerStartMs} (ms since the epoch). / Prozess`);
      expect(line).toContain(`Process ${row.pid} received ${row.signal} from owned execution ${row.label} (killing process ${row.killer}): ${row.reason}`);
      expect(line).toContain(` / Prozess ${row.pid} erhielt ${row.signal} von der eigenen Ausführung ${row.label} (beendender Prozess ${row.killer}): ${row.reason}`);
    }
    const run = spawnSync("python3", ["-I", join(ownerRoot, "🧪️tests/🐍️.py"), join(ownerRoot, "🧬️schema/🔣️.json"), join(ownerRoot, "🧪️tests/🧫️fixtures/🔣️.json")], { encoding: "utf8" });
    expect(run.status, run.stderr).toBe(0);
    expect(JSON.parse(run.stdout)).toEqual(fixture.records.map((row) => ownedKillRecordLineV1(row)));
  });

  test("never signals a child that has already exited", async () => {
    const child = spawn(process.execPath, ["-e", ""], { stdio: "ignore" });
    await new Promise<void>((accept) => child.once("exit", () => accept()));
    const signals: unknown[][] = [];
    const original = process.kill;
    process.kill = ((...args: unknown[]) => { signals.push(args); return true; }) as typeof process.kill;
    try {
      terminateOwnedChildTree(child);
    } finally {
      process.kill = original;
    }
    expect(signals).toEqual([]);
  });
});

describe("sendRecordedSignalV1", () => {
  test("rejects an unsupported system signal before delivery", () => {
    const notes: unknown[] = [], sent: string[] = [];
    const store = ((input: unknown) => { notes.push(input); return undefined; }) as never;
    expect(sendRecordedSignalV1(4711, "SIGUSR1", "test", store, (pid, signal) => { sent.push(`${signal} ${pid}`); })).toBe(false);
    expect(sent).toEqual([]);
    expect(notes).toEqual([{ reason: "refused:signal-unknown test", target: 4711, signal: "SIGUSR1" }]);
  });
  test("notes sender, target, signal and reason before it signals, and the continue signal is sent without a note", () => {
    const notes: unknown[] = [], sent: string[] = [];
    const store = ((input: unknown) => { notes.push(input); return undefined; }) as never;
    const send = (pid: number, signal: NodeJS.Signals) => { sent.push(`${signal} ${pid}`); };
    expect(sendRecordedSignalV1(4711, "SIGKILL", "warden-cancel 4711.abcd danger/swap-ceiling", store, send)).toBe(true);
    expect(sendRecordedSignalV1(-4711, "SIGTERM", "deadline", store, send)).toBe(true);
    expect(sendRecordedSignalV1(4711, "SIGSTOP", "pause", store, send)).toBe(true);
    expect(sendRecordedSignalV1(4711, "SIGCONT", "pause", store, send)).toBe(true);
    expect(notes).toEqual([{ reason: "warden-cancel 4711.abcd danger/swap-ceiling", target: 4711, signal: "SIGKILL" }, { reason: "deadline", target: -4711, signal: "SIGTERM" }, { reason: "pause", target: 4711, signal: "SIGSTOP" }]);
    expect(sent).toEqual(["SIGKILL 4711", "SIGTERM -4711", "SIGSTOP 4711", "SIGCONT 4711"]);
  });
  test("a pid that is gone answers false and a store that fails never stops the signal", () => {
    const failing = (() => { throw Error("disk full"); }) as never;
    expect(sendRecordedSignalV1(4711, "SIGKILL", "x", failing, () => undefined)).toBe(true);
    expect(sendRecordedSignalV1(4711, "SIGKILL", "x", (() => undefined) as never, () => { throw Error("ESRCH"); })).toBe(false);
  });
  test("the reserved ids are refused with a note and never sent", () => {
    const notes: unknown[] = [], sent: string[] = [];
    const store = ((input: unknown) => { notes.push(input); return undefined; }) as never;
    for (const target of [0, 1, -1]) expect(sendRecordedSignalV1(target, "SIGSTOP", "pause", store, (pid, signal) => { sent.push(`${signal} ${pid}`); })).toBe(false);
    expect(sent).toEqual([]);
    expect(notes).toEqual([0, 1, -1].map((target) => ({ reason: `refused:${target < 0 ? "group" : "pid"}-reserved pause`, target, signal: "SIGSTOP" })));
  });
  test("a real child is ended and the record names it", () => {
    const directory = mkdtempSync(join(tmpdir(), "send-recorded-"));
    const child = spawn(process.execPath, ["-e", "setInterval(()=>{},1000)"], { stdio: "ignore" });
    try {
      const store = ((input: { reason: string; target?: number; signal?: string }) => recordKillV1(input, directory)) as never;
      expect(sendRecordedSignalV1(child.pid!, "SIGKILL", "warden-cancel test", store)).toBe(true);
      expect(killSenderV1(child.pid!, directory)).toContain("warden-cancel test [warden-cancel, SIGKILL]");
    } finally { child.kill("SIGKILL"); rmSync(directory, { recursive: true, force: true }); }
  });
});
