import { afterAll, describe, expect, test } from "bun:test";
import { spawn, spawnSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describeSessionSweepV1, orphanedSessionProcessesV1, OWNED_SESSION_POLICY_V1, ownedSessionEnvironmentV1, ownedSessionTokenV1, ownedSweepProgramV1, ownerOfSessionTokenV1, parseTaggedSessionRowsV1, sessionSweepDueV1, sweepBeforeOwnedCommandV1, sweepOrphanedSessionsV1, type TaggedSessionProcessV1 } from "../🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };

/** 🧪️ Session ownership law of the TypeScript twin: the same fixture as the native twin and an independent Python oracle reach the same tagged rows and orphans.
 * @see ../🦀️.rs */
const alive = new Set<number>(fixture.darwin.alive);
const oracle = (): { tagged: TaggedSessionProcessV1[]; orphans: number[] } => {
  const run = spawnSync("python3", ["-I", join(import.meta.dir, "🐍️.py"), join(import.meta.dir, "../../🧬️schema/🔣️.json"), join(import.meta.dir, "🔣️.json")], { encoding: "utf8" });
  expect(run.status, run.stderr).toBe(0);
  return JSON.parse(run.stdout);
};
const leftovers: number[] = [];
afterAll(() => { for (const pid of leftovers) try { process.kill(pid, "SIGKILL"); } catch {} });

describe("owned session tokens", () => {
  test("a token names its owner and nothing else does", () => {
    expect(ownerOfSessionTokenV1(ownedSessionTokenV1(4711, 1797600000000))).toBe(4711);
    for (const bad of ["", "x-1", "1-1", "0-5", "12-", "12-3x", "12"]) expect(ownerOfSessionTokenV1(bad), bad).toBeUndefined();
    expect(ownedSessionEnvironmentV1(4711)[OWNED_SESSION_POLICY_V1.tokenVariable]).toMatch(/^4711-\d+$/u);
  });
  test("only the declared build programs are swept", () => {
    expect(["cargo", "/x/bin/rustc", "C:\\x\\cargo.exe"].map(ownedSweepProgramV1)).toEqual([true, true, true]);
    expect(["bun", "rustc-fake", "repo"].map(ownedSweepProgramV1)).toEqual([false, false, false]);
  });
});

describe("sweep of orphaned build processes", () => {
  test("the fixture rows are tagged and only ownerless build programs are orphans, as the independent oracle says", () => {
    const tagged = parseTaggedSessionRowsV1(fixture.darwin.text);
    expect(tagged).toEqual(fixture.darwin.tagged);
    expect(orphanedSessionProcessesV1(tagged, (pid) => alive.has(pid)).map((row) => row.pid)).toEqual(fixture.darwin.orphans);
    expect(oracle().tagged).toEqual(fixture.darwin.tagged);
    expect(oracle().orphans).toEqual(fixture.darwin.orphans);
  });
  test("the sweep ends the tree of every orphan once, reports in both languages and spares the rest", async () => {
    const ended: number[] = [], said: string[] = [];
    const found = await sweepOrphanedSessionsV1({ tagged: async () => parseTaggedSessionRowsV1(fixture.darwin.text), alive: (pid) => alive.has(pid), terminate: async (pid) => { ended.push(pid); }, report: (text) => said.push(text) });
    expect(found.map((row) => row.pid)).toEqual(fixture.darwin.orphans);
    expect(ended).toEqual(fixture.darwin.orphans);
    expect(said).toHaveLength(1);
    expect(said[0]).toBe(describeSessionSweepV1(found));
    expect(said[0]).toContain(" / ");
    expect(said[0]).toContain("verwaiste");
    expect(await sweepOrphanedSessionsV1({ tagged: async () => [], terminate: async () => { throw new Error("nothing to end"); }, report: () => { throw new Error("nothing to say"); } })).toEqual([]);
  });
  test("the sweep is throttled by a marker and only runs before a build program", async () => {
    const directory = mkdtempSync(join(tmpdir(), "semio-session-due-"));
    try {
      expect(sessionSweepDueV1(Date.now(), directory)).toBe(true);
      expect(sessionSweepDueV1(Date.now(), directory)).toBe(false);
      expect(sessionSweepDueV1(Date.now() + OWNED_SESSION_POLICY_V1.sweepIntervalMilliseconds + 1000, directory)).toBe(true);
    } finally { rmSync(directory, { recursive: true, force: true }); }
    let swept = 0;
    const host = { due: () => true, tagged: async () => { swept += 1; return []; } };
    await sweepBeforeOwnedCommandV1("bun", host);
    await sweepBeforeOwnedCommandV1("cargo", host);
    expect(swept).toBe(1);
  });
  test.skipIf(process.platform === "win32")("a real process whose session is gone is found by its token and ended, a living owner's is not", async () => {
    const finished = spawn("true", { stdio: "ignore" });
    const owner = finished.pid!;
    await new Promise<void>((done) => finished.on("exit", () => done()));
    const start = (token: number) => { const child = spawn(process.execPath, ["-e", "setTimeout(() => {}, 300000)"], { argv0: "rustc", stdio: "ignore", env: { ...process.env, [OWNED_SESSION_POLICY_V1.tokenVariable]: ownedSessionTokenV1(token) } }); leftovers.push(child.pid!); return child; };
    const orphan = start(owner), kept = start(process.pid);
    await Bun.sleep(500);
    const exited = new Promise<void>((done) => orphan.on("exit", () => done()));
    const found = await sweepOrphanedSessionsV1({ report: () => {} });
    expect(found.map((row) => row.pid)).toContain(orphan.pid!);
    expect(found.map((row) => row.pid)).not.toContain(kept.pid!);
    await exited;
    expect(() => process.kill(kept.pid!, 0)).not.toThrow();
    kept.kill("SIGKILL");
  });
});
