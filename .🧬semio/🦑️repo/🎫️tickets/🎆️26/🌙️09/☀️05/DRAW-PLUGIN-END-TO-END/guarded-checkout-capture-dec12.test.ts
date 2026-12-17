import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { chmod, lstat, mkdir, mkdtemp, readFile, readdir, rm, symlink, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import fixture from "./guarded-checkout-capture-dec12.json" with { type: "json" };

const source = resolve("🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts");
const staged = process.env.DRAW_CHECKOUT_CAPTURE_STAGE;
if (staged) {
  Bun.plugin({
    name: "draw-staged-checkout-capture",
    setup(build) {
      build.onLoad({ filter: /📸️checkout-snapshot[\\/]🟦️\.ts$/ }, ({ path }) => {
        expect(path).toBe(source);
        return { contents: readFileSync(staged, "utf8"), loader: "ts" };
      });
      build.onLoad({ filter: /📸️checkout-snapshot[\\/]📦️row-table[\\/]🟦️\.ts$/ }, () => ({
        contents: readFileSync(staged.replace("guarded-checkout-", "guarded-rows-"), "utf8"), loader: "ts",
      }));
    },
  });
}
const capture = await import(source);
const digest = (value: string | Uint8Array) => createHash("sha256").update(value).digest("hex");
const write = (value: string, executable = false) => {
  const contents = Buffer.from(value);
  return { kind: "write", contents, sha256: digest(contents), executable } as const;
};
const patches = () => fixture.changes.map(change => ({
  path: "art/" + change.path,
  base: change.base === null ? null : digest(change.base),
  change: change.after === null ? { kind: "delete" } : write(change.after, change.path === "new/fixture"),
}));
const generated = new URL("./🗑️generated/", import.meta.url);

async function useWorkspace(body) {
  const scratch = await mkdtemp(fileURLToPath(new URL("c-", generated)));
  const workspace = join(scratch, "w");
  const request = {
    workspace, state: join(scratch, "m"), environment: { SEMIO_LAND_CACHE: join(scratch, "s") },
    entries: ["art"], settle: false, retention: { minimumFreeBytes: 0 },
    observation: { settleMilliseconds: 0 },
  };
  try {
    for (const [name, value] of Object.entries(fixture.base)) {
      const path = join(workspace, "art", ...name.split("/"));
      await mkdir(dirname(path), { recursive: true });
      await writeFile(path, value);
    }
    return await body(request);
  } finally {
    await rm(scratch, { recursive: true, force: true });
  }
}

test("seals exact added, replaced and deleted checkout bytes against an untouched base", async () => {
  expect(typeof capture.captureGuardedCheckoutSnapshotV1).toBe("function");
  await useWorkspace(async request => {
    const base = await capture.captureCheckoutSnapshotV1(request);
    const result = await capture.captureGuardedCheckoutSnapshotV1(request, patches());
    expect(result.baseDigest).toBe(base.digest);
    expect(result.snapshot.digest).not.toBe(base.digest);
    const names = Object.entries(fixture.candidate).sort(([a], [b]) => a < b ? -1 : a > b ? 1 : 0);
    const rows = names.map(([name, value]) => `f\tart/${name}\t${digest(value)}\t${name === "new/fixture" ? "x" : "-"}\n`).join("");
    expect(result.snapshot.digest).toBe(digest(rows));
    for (const [name, value] of names)
      expect(await readFile(join(result.snapshot.root, "art", ...name.split("/")), "utf8")).toBe(value);
    await expect(lstat(join(result.snapshot.root, "art", "old"))).rejects.toMatchObject({ code: "ENOENT" });
    for (const [name, value] of Object.entries(fixture.base)) {
      expect(await readFile(join(base.root, "art", name), "utf8")).toBe(value);
      expect(await readFile(join(request.workspace, "art", name), "utf8")).toBe(value);
    }
    expect((await capture.verifyCheckoutSnapshotV1(result.snapshot.root, { strictLinks: true, immutableFiles: true })).ok).toBe(true);
  });
});

test("rejects stale bytes, overlapping paths, excluded paths, and changed payload digests", async () => {
  expect(typeof capture.captureGuardedCheckoutSnapshotV1).toBe("function");
  await useWorkspace(async request => {
    const original = patches();
    for (const changes of [
      [{ ...original[0], base: digest("stale") }],
      [original[0], { path: "art/doc/sub", base: null, change: write("conflict") }],
      [{ path: "art/New/a", base: null, change: write("a") }, { path: "art/new/b", base: null, change: write("b") }],
      [{ path: ".cache/file", base: null, change: write("excluded") }],
      [{ path: "art/../escape", base: null, change: write("invalid") }],
      [{ ...original[0], change: { ...write("changed"), sha256: digest("original payload") } }],
    ]) await expect(capture.captureGuardedCheckoutSnapshotV1(request, changes)).rejects.toThrow();
    const generations = capture.checkoutSnapshotBaseV1(request.workspace, request.environment);
    expect((await readdir(generations).catch(() => [])).filter(name => /^[a-f0-9]{12,}$/u.test(name) || name.startsWith(".t"))).toEqual([]);
  });
});

test.skipIf(process.platform === "win32")("refuses a staged addition through a captured symlink", async () => {
  expect(typeof capture.captureGuardedCheckoutSnapshotV1).toBe("function");
  await useWorkspace(async request => {
    await symlink("doc", join(request.workspace, "art", "pointer"));
    await expect(capture.captureGuardedCheckoutSnapshotV1(request, [
      { path: "art/pointer/escape", base: null, change: write("escape") },
    ])).rejects.toThrow();
    expect(await readFile(join(request.workspace, "art", "doc"), "utf8")).toBe(fixture.base.doc);
  });
});

test("cancellation during seal leaves the prior immutable base intact", async () => {
  expect(typeof capture.captureGuardedCheckoutSnapshotV1).toBe("function");
  await useWorkspace(async request => {
    const base = await capture.captureCheckoutSnapshotV1(request);
    const stop = new AbortController();
    const reason = new Error("cancel guarded seal");
    const result = capture.captureGuardedCheckoutSnapshotV1({
      ...request, signal: stop.signal,
      onProgress: event => { if (event.phase === "seal") stop.abort(reason); },
    }, patches());
    await expect(result).rejects.toBe(reason);
    expect(await readFile(join(base.root, "art", "doc"), "utf8")).toBe(fixture.base.doc);
    const entries = await readdir(capture.checkoutSnapshotBaseV1(request.workspace, request.environment));
    expect(entries.filter(name => /^[a-f0-9]{12}$/u.test(name))).toEqual([base.id]);
  });
});

test("refuses to reuse or replace a retained candidate with altered physical bytes", async () => {
  expect(typeof capture.captureGuardedCheckoutSnapshotV1).toBe("function");
  await useWorkspace(async request => {
    const result = await capture.captureGuardedCheckoutSnapshotV1(request, patches());
    const kept = join(result.snapshot.root, "art", "keep");
    const repeated = await capture.captureGuardedCheckoutSnapshotV1(request, patches());
    expect(repeated.snapshot.reused).toBe(true);
    await chmod(kept, 0o644);
    await writeFile(kept, "tampered");
    await chmod(kept, 0o444);
    await expect(capture.captureGuardedCheckoutSnapshotV1(request, patches())).rejects.toThrow();
    expect(await readFile(kept, "utf8")).toBe("tampered");
    expect(await readFile(join(request.workspace, "art", "keep"), "utf8")).toBe(fixture.base.keep);
  });
});

test("holds the exact guarded generation through its callback and releases it after failure", async () => {
  expect(typeof capture.withGuardedCheckoutSnapshotV1).toBe("function");
  await useWorkspace(async request => {
    const failure = new Error("consumer stopped");
    const prune = { ...request, retained: 0, maximumTotalBytes: 0 };
    let generation: string | undefined;
    await expect(capture.withGuardedCheckoutSnapshotV1(request, patches(), async ({ snapshot }) => {
      generation = snapshot.id;
      expect(await capture.pruneCheckoutSnapshotsV1(prune)).not.toContain(snapshot.id);
      expect(await readFile(join(snapshot.root, "art", "doc"), "utf8")).toBe(fixture.candidate.doc);
      throw failure;
    })).rejects.toBe(failure);
    expect(await capture.pruneCheckoutSnapshotsV1(prune)).toContain(generation!);
  });
});

test("discards a callback result when its original capture signal is cancelled", async () => {
  await useWorkspace(async request => {
    const stop = new AbortController();
    const reason = new Error("cancel held capture");
    let generation: string | undefined;
    await expect(capture.withGuardedCheckoutSnapshotV1({ ...request, signal: stop.signal }, patches(), async ({ snapshot }) => {
      generation = snapshot.id;
      stop.abort(reason);
      return "late result";
    })).rejects.toBe(reason);
    expect(await capture.pruneCheckoutSnapshotsV1({ ...request, retained: 0, maximumTotalBytes: 0 })).toContain(generation!);
  });
});
