import { afterAll, describe, expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./🧫️fixtures/🔣️.json" with { type: "json" };
import { sandboxParentsV1 } from "../../📐️layout/🟦️.ts";
import { processStartV1, readSandboxOwnerV1, sandboxOwnerAliveV1, sandboxRootAliveV1, sandboxVerdictV1, testRunTokenRunnerV1, writeSandboxOwnerV1 } from "../🟦️.ts";
import { releaseSandboxRootV1, sweepSandboxParentsV1 } from "../../🧹️image-sweep/🟦️.ts";

const base = realpathSync(mkdtempSync(join(tmpdir(), "so-")));
afterAll(() => { rmSync(base, { recursive: true, force: true }); });
const realOf = (path: string): string => { try { return realpathSync(path); } catch { return path; } };

describe("owner identity", () => {
  test("the schema fixes the owner row and a recycled pid is not the owner", () => {
    const root = mkdtempSync(join(base, "o-")), owner = writeSandboxOwnerV1(root);
    expect(owner.pid).toBe(process.pid);
    expect(readSandboxOwnerV1(root)).toEqual(owner);
    expect(sandboxOwnerAliveV1(owner)).toBe(true);
    expect(sandboxOwnerAliveV1({ ...owner, start: "Mon Jan  1 00:00:00 2001" })).toBe(false);
    writeFileSync(join(root, ".owner"), String(process.pid));
    expect(readSandboxOwnerV1(root)).toEqual({ version: 1, pid: process.pid, start: null, run: null });
    expect(Object.keys(schema.definitions.Owner.properties).sort()).toEqual(Object.keys(owner).sort());
  });
  test("an owner registered under a test run token is gone when the runner of that run is gone, whatever its own pid does", () => {
    const root = mkdtempSync(join(base, "t-")), dead = 2 ** 22 + 777;
    expect(testRunTokenRunnerV1(`${dead}-0a1b2c`)).toBe(dead);
    expect(testRunTokenRunnerV1("nonsense")).toBeUndefined();
    expect(testRunTokenRunnerV1(null)).toBeUndefined();
    const orphaned = writeSandboxOwnerV1(root, process.pid, processStartV1(process.pid), `${dead}-0a1b2c`);
    expect(orphaned.run).toBe(`${dead}-0a1b2c`);
    expect(readSandboxOwnerV1(root)).toEqual(orphaned);
    expect(sandboxOwnerAliveV1(orphaned)).toBe(false);
    expect(sandboxRootAliveV1(root, Date.now() + 10 ** 9)).toBe(false);
    const attended = writeSandboxOwnerV1(root, process.pid, processStartV1(process.pid), `${process.pid}-0a1b2c`);
    expect(sandboxOwnerAliveV1(attended)).toBe(true);
    writeFileSync(join(root, ".owner"), JSON.stringify({ version: 1, pid: process.pid, start: null }));
    expect(readSandboxOwnerV1(root)).toEqual({ version: 1, pid: process.pid, start: null, run: null });
  });
  test("the start time of a process agrees with the system tool", () => {
    const independent = spawnSync("/bin/ps", ["-o", "lstart=", "-p", String(process.pid)], { encoding: "utf8" }).stdout.trim();
    expect(processStartV1(process.pid)).toBe(independent);
    expect(processStartV1(2 ** 22 + 12345)).toBeNull();
  });
});

describe("liveness and sweep", () => {
  test("a sandbox lives while its owner runs, and a sandbox without an owner row only within the grace", () => {
    for (const row of fixture.liveness) expect(sandboxVerdictV1(row.owner as "alive" | "dead" | "none", row.ageMilliseconds), row.id).toBe(row.alive);
  });
  test("the real owner files and directory ages decide the same way", () => {
    const root = mkdtempSync(join(base, "v-")), now = Date.now();
    expect(sandboxRootAliveV1(root, now)).toBe(true);
    expect(sandboxRootAliveV1(root, now + schema.definitions.Protocol.const.ownerlessGraceMilliseconds + 1)).toBe(false);
    expect(sandboxRootAliveV1(join(root, "missing"), now)).toBe(false);
    writeSandboxOwnerV1(root);
    expect(sandboxRootAliveV1(root, now + 10 ** 9)).toBe(true);
    writeSandboxOwnerV1(root, 2 ** 22 + 4321, null, null);
    expect(sandboxRootAliveV1(root, now)).toBe(false);
  });
  test("the parents the layout can choose, on every platform, are the ones of the fixture", () => {
    for (const row of fixture.parents) {
      const got = sandboxParentsV1({ extra: row.extra, environment: row.environment, temporary: row.temporary, short: row.short, uid: row.uid, platform: row.platform as NodeJS.Platform });
      expect({ id: row.id, roots: got.roots, sessions: got.sessions }, row.id).toEqual({ id: row.id, roots: row.roots.map(realOf), sessions: row.sessions.map(realOf) });
    }
  });
  test("dead roots below the parents are removed while live, young and foreign entries stay", () => {
    const parent = realOf(mkdtempSync(join(base, "p-"))), make = (name: string, owner: "dead" | "live" | "none"): string => {
      const root = join(parent, name);
      mkdirSync(root);
      if (owner === "dead") writeSandboxOwnerV1(root, 2 ** 22 + 99, null, null);
      if (owner === "live") writeSandboxOwnerV1(root);
      return root;
    };
    const dead = make("rDead01", "dead"), live = make("rLive01", "live"), young = make("rYoung1", "none"), foreign = make("foreign", "dead");
    expect(sweepSandboxParentsV1({ parents: { roots: [parent], sessions: [] }, leaked: { images: () => [] } })).toMatchObject({ sandboxesRemoved: 1, sandboxesKept: 2 });
    expect([dead, live, young, foreign].map(path => existsSync(path))).toEqual([false, true, true, true]);
  });
  test("a released root is gone", () => {
    const root = mkdtempSync(join(base, "r-"));
    expect(releaseSandboxRootV1(root)).toBe(true);
    expect(existsSync(root)).toBe(false);
  });
});
