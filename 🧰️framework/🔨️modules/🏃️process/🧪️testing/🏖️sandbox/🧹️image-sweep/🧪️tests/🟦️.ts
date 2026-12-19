import { afterAll, describe, expect, test } from "bun:test";
import { spawn, spawnSync } from "node:child_process";
import Ajv from "ajv";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, utimesSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./🧫️fixtures/🔣️.json" with { type: "json" };
import { testPythonV1 } from "../../../🧰️toolchain/🟦️.ts";
import { sandboxParentsV1 } from "../../📐️layout/🟦️.ts";
import { createTestSandboxV1 } from "../../📁️root/🟦️.ts";
import { attachedDiskImagesV1 } from "../../🖼️images/🟦️.ts";
import { assertNoSandboxImagesAttachedV1, classifyAttachedImagesV1, describeImageSplitV1, describeLeakedSandboxesV1, processStartV1, readSandboxOwnerV1, recordSandboxImagesV1, releaseSandboxRootV1, sandboxOwnerAliveV1, sandboxRootAliveV1, sandboxVerdictV1, sweepLeakedSandboxImagesV1, sweepSandboxParentsV1, writeSandboxOwnerV1 } from "../🟦️.ts";

const hdiutil = (...args: string[]) => spawnSync("/usr/bin/hdiutil", args, { encoding: "utf8" });
const base = realpathSync(mkdtempSync(join(tmpdir(), "sw-")));
afterAll(() => { for (const row of attachedDiskImagesV1()) if (row.image.startsWith(base + "/")) hdiutil("detach", "-force", row.device || row.target); rmSync(base, { recursive: true, force: true }); });

function attachPair(name: string, ownerPid: number): { sandbox: string; outer: string; inner: string } {
  const sandbox = join(base, ".cache", "test-sandbox", name), outerDirectory = join(sandbox, ".cache", "b", "o"), outer = join(outerDirectory, "fixed.dmg"), mount = join(outerDirectory, "m");
  mkdirSync(mount, { recursive: true });
  writeSandboxOwnerV1(sandbox, ownerPid);
  expect(hdiutil("create", "-size", "8m", "-fs", "HFS+", "-volname", "swo", outer).status).toBe(0);
  expect(hdiutil("attach", "-nobrowse", "-mountpoint", mount, outer).status).toBe(0);
  const nestedDirectory = join(mount, "tmp", "gf-abc"), inner = join(nestedDirectory, "fixed.dmg");
  mkdirSync(join(nestedDirectory, "m"), { recursive: true });
  expect(hdiutil("create", "-size", "2m", "-fs", "HFS+", "-volname", "swi", inner).status).toBe(0);
  expect(hdiutil("attach", "-nobrowse", "-mountpoint", join(nestedDirectory, "m"), inner).status).toBe(0);
  return { sandbox, outer: realpathSync(outer), inner: realpathSync(inner) };
}
const listed = (image: string) => attachedDiskImagesV1().some(row => row.image === image);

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
  test("the start time of a process agrees with the system tool", () => {
    const independent = spawnSync("/bin/ps", ["-o", "lstart=", "-p", String(process.pid)], { encoding: "utf8" }).stdout.trim();
    expect(processStartV1(process.pid)).toBe(independent);
    expect(processStartV1(2 ** 22 + 12345)).toBeNull();
  });
});

describe("classification and messages", () => {
  const rows = [
    { image: "/r/.cache/b/o/fixed.dmg", target: "/a", device: "/dev/disk1" },
    { image: "/r/.cache/test-sandbox/rAAAAAA/.cache/b/o/fixed.dmg", target: "/b", device: "/dev/disk2" },
    { image: "/r/.cache/test-sandbox/rBBBBBB/.cache/b/l/fixed.dmg", target: "/c", device: "/dev/disk3" },
    { image: "/x/scratch/fixed.dmg", target: "/d", device: "/dev/disk4" },
  ];
  test("ours, leaked and foreign are told apart and worded in both languages", () => {
    const got = classifyAttachedImagesV1(rows, root => root.endsWith("rAAAAAA"));
    expect(got.map(row => row.kind)).toEqual(["ours", "ours", "leaked", "foreign"]);
    const split = { total: 4, ours: 2, leaked: 1, foreign: 1 };
    expect(describeImageSplitV1("en", split)).toBe("4 disk images are attached: 2 are ours, 1 belong to dead test sandboxes and 1 are foreign");
    expect(describeImageSplitV1("de", split)).toContain("1 gehören toten Test-Sandboxes");
  });
});

const realOf = (path: string): string => { try { return realpathSync(path); } catch { return path; } };
const python = spawnSync(testPythonV1() ?? "python3", ["--version"], { encoding: "utf8" }).status === 0;
type FakeImage = { image: string; target: string; device: string };

describe("the classification table", () => {
  test("the fixture is closed data", () => {
    const ajv = new Ajv({ strict: true });
    expect(ajv.compile(schema.definitions.ClassificationCases)(fixture.classification)).toBe(true);
    expect(ajv.compile(schema.definitions.LivenessCases)(fixture.liveness)).toBe(true);
    expect(ajv.compile(schema.definitions.ParentCases)(fixture.parents)).toBe(true);
  });
  test("every image row gets its kind and sandbox, including the short host base of the incident", () => {
    for (const row of fixture.classification) {
      const [got] = classifyAttachedImagesV1([{ image: row.image, target: "/t", device: "/dev/disk9" }], () => row.alive);
      expect([row.id, got!.kind, got!.sandbox ?? null], row.id).toEqual([row.id, row.kind, row.sandbox]);
    }
  });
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
    writeSandboxOwnerV1(root, 2 ** 22 + 4321, null);
    expect(sandboxRootAliveV1(root, now)).toBe(false);
  });
  test("the parents the layout can choose, on every platform, are the ones of the fixture", () => {
    for (const row of fixture.parents) {
      const got = sandboxParentsV1({ extra: row.extra, environment: row.environment, temporary: row.temporary, short: row.short, uid: row.uid, platform: row.platform as NodeJS.Platform });
      expect({ id: row.id, roots: got.roots, sessions: got.sessions }, row.id).toEqual({ id: row.id, roots: row.roots.map(realOf), sessions: row.sessions.map(realOf) });
    }
  });
  test.skipIf(!python)("the independent Python oracle replays the same fixture with the same outcome", () => {
    const run = spawnSync(testPythonV1() ?? "python3", ["-I", join(import.meta.dir, "🐍️.py"), join(import.meta.dir, "../🧬️schema/🔣️.json"), join(import.meta.dir, "🧫️fixtures/🔣️.json")], { encoding: "utf8" });
    expect(run.stdout + run.stderr).toBe("");
    expect(run.status).toBe(0);
  });
  test("the dead sandboxes still holding images are named in both languages, a few by name", () => {
    expect(describeLeakedSandboxesV1("en", [])).toBe("");
    expect(describeLeakedSandboxesV1("en", ["/a/rAAAAAA", "/a/rBBBBBB"])).toBe("dead test sandboxes still holding images: /a/rAAAAAA, /a/rBBBBBB");
    expect(describeLeakedSandboxesV1("de", ["/a/r1", "/a/r2", "/a/r3", "/a/r4", "/a/r5"])).toBe("tote Test-Sandboxes halten noch Images: /a/r1, /a/r2, /a/r3 und 2 weitere");
  });
});

describe("the sweep of every sandbox parent with injected images", () => {
  function sandbox(parent: string, name: string, kind: "dead" | "live" | "ownerless-old" | "ownerless-young"): { root: string; outer: FakeImage; inner: FakeImage } {
    const root = join(parent, name), mount = join(root, ".cache", "b", "o", "m"), nested = join(mount, "tmp", "gf-abc");
    mkdirSync(mount, { recursive: true });
    if (kind === "dead") writeSandboxOwnerV1(root, 2 ** 22 + 99, null);
    if (kind === "live") writeSandboxOwnerV1(root);
    if (kind === "ownerless-old") utimesSync(root, 1, 1);
    return {
      root,
      outer: { image: join(root, ".cache", "b", "o", "fixed.dmg"), target: mount, device: "/dev/disk" + (Math.floor(Math.random() * 9000) + 100) },
      inner: { image: join(nested, "fixed.dmg"), target: join(nested, "m"), device: "/dev/disk" + (Math.floor(Math.random() * 9000) + 9100) },
    };
  }
  function fakes(rows: FakeImage[], refuse: readonly string[] = []) {
    const order: string[] = [];
    return {
      order,
      images: () => rows.map(row => ({ ...row })),
      detach: (target: string): boolean => {
        const row = rows.find(item => item.target === target);
        if (row === undefined || refuse.includes(row.image) || rows.some(other => other !== row && other.image.startsWith(row.target + "/"))) return false;
        order.push(row.image);
        rows.splice(rows.indexOf(row), 1);
        return true;
      },
    };
  }
  test("dead owners of the temporary directory and of the short host base are detached innermost first and their roots removed, live and young ones stay", () => {
    const temporary = realOf(mkdtempSync(join(base, "t-"))), short = realOf(mkdtempSync(join(base, "h-"))), parents = { roots: [join(temporary, "sg"), join(short, "sg")], sessions: [] };
    const deadTemporary = sandbox(parents.roots[0]!, "r73BCSI", "dead"), ownerless = sandbox(parents.roots[1]!, "rCzcJOy", "ownerless-old"), live = sandbox(parents.roots[1]!, "rLive01", "live"), young = sandbox(parents.roots[0]!, "rYoung1", "ownerless-young");
    const rows = [deadTemporary, ownerless, live, young].flatMap(item => [item.outer, item.inner]).sort((left, right) => right.image.length - left.image.length), fake = fakes(rows);
    const report = sweepSandboxParentsV1({ parents, leaked: { images: fake.images, detach: fake.detach } });
    expect(report).toMatchObject({ total: 8, leaked: 4, ours: 4, detached: 4, failed: 0, sandboxesRemoved: 2, sandboxesKept: 2, leakedSandboxes: [] });
    for (const item of [deadTemporary, ownerless]) expect(fake.order.indexOf(item.inner.image)).toBeLessThan(fake.order.indexOf(item.outer.image));
    expect(fake.order.sort()).toEqual([deadTemporary, ownerless].flatMap(item => [item.outer.image, item.inner.image]).sort());
    expect([deadTemporary, ownerless].map(item => existsSync(item.root))).toEqual([false, false]);
    expect([live, young].map(item => existsSync(item.root))).toEqual([true, true]);
    expect(sweepSandboxParentsV1({ parents, leaked: { images: fake.images, detach: fake.detach } })).toMatchObject({ leaked: 0, detached: 0, sandboxesRemoved: 0, sandboxesKept: 2 });
  });
  test("a dead sandbox whose image refuses to detach is kept and named, and the images of live sandboxes are never touched", () => {
    const parent = join(realOf(mkdtempSync(join(base, "b-"))), "sg"), stuck = sandbox(parent, "rStuck1", "dead"), fine = sandbox(parent, "rFine01", "dead"), live = sandbox(parent, "rLive02", "live");
    const rows = [stuck, fine, live].flatMap(item => [item.outer, item.inner]), fake = fakes(rows, [stuck.inner.image]);
    const report = sweepSandboxParentsV1({ parents: { roots: [parent], sessions: [] }, leaked: { images: fake.images, detach: fake.detach } });
    expect(report).toMatchObject({ leaked: 4, detached: 2, failed: 2, sandboxesRemoved: 1, sandboxesKept: 2, leakedSandboxes: [stuck.root] });
    expect(existsSync(stuck.root) && existsSync(live.root) && !existsSync(fine.root)).toBe(true);
    expect(fake.order.some(image => image.startsWith(live.root))).toBe(false);
  });
  test("session parents are detached through the session sweep and a throwing session sweep never stops the rest", () => {
    const seen: string[] = [];
    const report = sweepSandboxParentsV1({ parents: { roots: [], sessions: ["/a/st", "/b/st501"] }, leaked: { images: () => [], detach: () => true }, sessions: parent => { seen.push(parent); if (parent === "/a/st") throw Error("boom"); return 3; } });
    expect(seen).toEqual(["/a/st", "/b/st501"]);
    expect(report.detached).toBe(3);
  });
  test("a sandbox whose own pid still lives but whose test run runner is gone is leaked and its images are detached nested first", () => {
    const parent = join(realOf(mkdtempSync(join(base, "k-"))), "sg"), orphan = sandbox(parent, "rOrph01", "dead"), kept = sandbox(parent, "rKept01", "dead");
    writeSandboxOwnerV1(orphan.root, process.pid, processStartV1(process.pid), `${2 ** 22 + 31}-0a1b2c3d`);
    writeSandboxOwnerV1(kept.root, process.pid, processStartV1(process.pid), `${process.pid}-0a1b2c3d`);
    const fake = fakes([orphan.outer, orphan.inner, kept.outer, kept.inner]);
    const report = sweepSandboxParentsV1({ parents: { roots: [parent], sessions: [] }, leaked: { images: fake.images, detach: fake.detach } });
    expect(report).toMatchObject({ leaked: 2, ours: 2, detached: 2, failed: 0, sandboxesRemoved: 1, sandboxesKept: 1 });
    expect(fake.order).toEqual([orphan.inner.image, orphan.outer.image]);
    expect(existsSync(orphan.root)).toBe(false);
    expect(existsSync(kept.root)).toBe(true);
  });
  test("every ledger row carries the test run token of the registering process", () => {
    const parent = realOf(mkdtempSync(join(base, "l-"))), made = sandbox(parent, "rLedg01", "dead");
    writeSandboxOwnerV1(made.root, process.pid, processStartV1(process.pid), "4242-feedbeef");
    expect(recordSandboxImagesV1(made.root, [made.outer])).toBe(1);
    const row = JSON.parse(readFileSync(join(made.root, ".images.jsonl"), "utf8").trim()) as { run: string | null };
    expect(row.run).toBe("4242-feedbeef");
  });
  test("the harness assertion names the images a test left attached in both languages and passes when none is left", () => {
    const parent = realOf(mkdtempSync(join(base, "h-"))), made = sandbox(parent, "rAsrt01", "live");
    const list = `${made.outer.image}, ${made.inner.image}`;
    expect(() => assertNoSandboxImagesAttachedV1(made.root, () => [made.outer, made.inner])).toThrow(`a test left disk images attached below ${made.root}: ${list} / ein Test ließ Disk-Images eingehängt unter ${made.root}: ${list}`);
    expect(() => assertNoSandboxImagesAttachedV1(made.root, () => [])).not.toThrow();
    expect(() => assertNoSandboxImagesAttachedV1(made.root, () => [{ image: join(parent, "elsewhere", "fixed.dmg") }])).not.toThrow();
  });
  test("a root is released only once no image stays attached, so a busy image keeps its owner row", () => {
    const parent = realOf(mkdtempSync(join(base, "q-"))), busy = sandbox(parent, "rBusy01", "dead"), free = sandbox(parent, "rFree01", "dead");
    writeSandboxOwnerV1(busy.root);
    expect(releaseSandboxRootV1(busy.root, { detach: () => [], images: () => [busy.outer] })).toBe(false);
    expect(readSandboxOwnerV1(busy.root)?.pid).toBe(process.pid);
    expect(releaseSandboxRootV1(free.root, { detach: () => [], images: () => [] })).toBe(true);
    expect(existsSync(free.root)).toBe(false);
  });
});

describe.skipIf(process.platform !== "darwin")("real attached images", () => {
  test("a sandbox whose owner process was killed leaves nested images that the sweep detaches nested first and removes the sandbox of, while a live sandbox stays", async () => {
    const child = spawn("/bin/sleep", ["300"], { stdio: "ignore" });
    await new Promise<void>(done => child.once("spawn", () => done()));
    const dead = attachPair("rDead01", child.pid!), live = attachPair("rLive01", process.pid);
    expect(recordSandboxImagesV1(dead.sandbox)).toBe(2);
    expect(recordSandboxImagesV1(dead.sandbox)).toBe(0);
    const rows = readFileSync(join(dead.sandbox, ".images.jsonl"), "utf8").trim().split("\n").map(line => JSON.parse(line) as { device: string; image: string; pid: number; start: string | null });
    expect(rows.map(row => row.image).sort()).toEqual([dead.inner, dead.outer].sort());
    expect(rows.every(row => /^\/dev\/disk[0-9]+$/u.test(row.device) && row.pid === process.pid && row.start === processStartV1(process.pid))).toBe(true);
    child.kill("SIGKILL");
    await new Promise<void>(done => child.once("close", () => done()));
    const report = sweepLeakedSandboxImagesV1({ parents: [join(base, ".cache", "test-sandbox")], under: base });
    expect(report).toMatchObject({ leaked: 2, detached: 2, failed: 0, sandboxesRemoved: 1, sandboxesKept: 1 });
    expect(listed(dead.inner) || listed(dead.outer)).toBe(false);
    expect(existsSync(dead.sandbox)).toBe(false);
    expect(listed(live.outer) && listed(live.inner)).toBe(true);
    expect(existsSync(live.sandbox)).toBe(true);
    expect(sweepLeakedSandboxImagesV1({ parents: [join(base, ".cache", "test-sandbox")], under: base })).toMatchObject({ leaked: 0, detached: 0 });
  }, 120000);
  test("releasing a sandbox root detaches its attached images before it is removed, and the harness assertion then finds none", () => {
    const made = attachPair("rRelea1", process.pid);
    expect(listed(made.outer) && listed(made.inner)).toBe(true);
    expect(() => assertNoSandboxImagesAttachedV1(made.sandbox)).toThrow(made.outer);
    expect(releaseSandboxRootV1(made.sandbox)).toBe(true);
    expect(listed(made.outer) || listed(made.inner)).toBe(false);
    expect(existsSync(made.sandbox)).toBe(false);
    expect(() => assertNoSandboxImagesAttachedV1(made.sandbox)).not.toThrow();
  }, 120000);
  test("disposing a test sandbox with an attached image detaches it and removes the root", () => {
    const shortParent = realpathSync(mkdtempSync("/tmp/sd-"));
    const sandboxRoot = createTestSandboxV1({ route: "image-release", parent: shortParent, heartbeat: false, reclaim: false, disposeAtTestEnd: false, session: { id: "image-release", worktree: base, resources: { tests: { root: "ir" } } } });
    const mount = join(sandboxRoot.root, "cache", "m"), image = join(sandboxRoot.root, "cache", "fixed.dmg");
    mkdirSync(mount, { recursive: true });
    expect(hdiutil("create", "-size", "4m", "-fs", "HFS+", "-volname", "swd", image).status).toBe(0);
    expect(hdiutil("attach", "-nobrowse", "-mountpoint", mount, image).status).toBe(0);
    const real = realpathSync(image);
    expect(listed(real)).toBe(true);
    sandboxRoot.dispose();
    expect(listed(real)).toBe(false);
    expect(existsSync(sandboxRoot.root)).toBe(false);
    rmSync(shortParent, { recursive: true, force: true });
  }, 120000);
});
