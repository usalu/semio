import { expect, test } from "bun:test";
import { rejects } from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { chmod, mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import portable from "./guarded-driver-portable-paths-dec12.json" with { type: "json" };

const root = "🧰️framework/🔨️modules/🏃️process/";
const ownerFile = resolve(root, "🏗️build/📸️checkout-snapshot/🟦️.ts");
const staged = process.env.DRAW_GUARDED_DRIVER_OWNER!;
Bun.plugin({
  name: "draw-driver-checkout",
  setup(build) {
    build.onLoad({ filter: /📸️checkout-snapshot[\\/]🟦️\.ts$/ }, ({ path }) => {
      expect(path).toBe(ownerFile);
      return { contents: readFileSync(staged, "utf8"), loader: "ts" };
    });
    build.onLoad({ filter: /📸️checkout-snapshot[\\/]🏠️short-base[\\/]🟦️\.ts$/ }, ({ path }) => {
      const source = readFileSync(path, "utf8");
      const volume = "volume=volumeOf(home)";
      expect(source.includes(volume)).toBe(true);
      return { contents: source.replace(volume, "volume=undefined"), loader: "ts" };
    });
  },
});
const { withGuardedCheckoutEditsV1 } = await import(ownerFile);
const { createScriptProcessEnvelope, withScriptProcessEnvelope, createIssuedResourceControlV1 } =
  await import(resolve(root, "🧭️routing/📥️invocation/🏃️process/🟦️.ts"));
const sha = (s: string) => createHash("sha256").update(s).digest("hex");
const scratch = new URL("./🗑️generated/g-", import.meta.url);
const edit = { path: "art/doc", base: sha("base"), bytes: Buffer.from("staged"), executable: false };

async function fixture(body) {
  const dir = await mkdtemp(fileURLToPath(scratch)), workspace = join(dir, "w");
  try {
    await mkdir(join(workspace, "art"), { recursive: true });
    await writeFile(join(workspace, "art", "doc"), "base");
    await mkdir(join(workspace, "art", "Existing"));
    await writeFile(join(workspace, "art", "Existing", "child"), "keep");
    const request = { workspace, entries: ["art"], environment: { SEMIO_LAND_CACHE: join(dir, "s") },
      retention: { minimumFreeBytes: 0 }, observation: { settleMilliseconds: 0 } };
    return await withScriptProcessEnvelope(
      createScriptProcessEnvelope({ version: 1, owner: "guarded-driver", maximumElapsedMilliseconds: 10000 }, {}, Date.now()),
      invocation => body(request, invocation));
  } finally { await rm(dir, { recursive: true, force: true }); }
}

test("refuses a guarded candidate whose existing physical bytes do not match its receipt", async () => {
  let consumed = false;
  await rejects(fixture(async (request, invocation) => {
    const control = createIssuedResourceControlV1(invocation, "guarded-driver:candidate", 0);
    const file = await withGuardedCheckoutEditsV1(request, control, [edit],
      async candidate => join(candidate.root, "art", "doc"));
    await chmod(file, 0o644);
    await writeFile(file, "tampered");
    await chmod(file, 0o444);
    try {
      await withGuardedCheckoutEditsV1(request, control, [edit], async () => { consumed = true; });
    } finally {
      expect(await readFile(file, "utf8")).toBe("tampered");
      expect(await readFile(join(request.workspace, "art", "doc"), "utf8")).toBe("base");
    }
  }), /not a checkout snapshot/u);
  expect(consumed).toBe(false);
});

test("rejects normalized aliases and platform-reserved spellings before capture", async () => {
  await fixture(async (request, invocation) => {
    const control = createIssuedResourceControlV1(invocation, "guarded-driver:portable", 0);
    for (const { paths, accepted } of portable) {
      const edits = paths.map(path => ({ path, base: null, bytes: Buffer.from(path), executable: false }));
      if (accepted) {
        await withGuardedCheckoutEditsV1(request, control, edits, async candidate => {
          for (const path of paths) expect(await readFile(join(candidate.root, path), "utf8")).toBe(path);
        });
      } else {
        await expect(withGuardedCheckoutEditsV1(request, control, edits, async () => {})).rejects.toThrow("guarded");
      }
    }
  });
});

test.each(["art/DOC", "art/existing/new"])("refuses a staged spelling that aliases captured %s", async path => {
  let consumed = false;
  await rejects(fixture(async (request, invocation) => {
    const control = createIssuedResourceControlV1(invocation, "guarded-driver:base-alias", 0);
    await withGuardedCheckoutEditsV1(request, control,
      [{ path, base: null, bytes: Buffer.from(path), executable: false }],
      async () => { consumed = true; });
  }), /guarded.*alias/iu);
  expect(consumed).toBe(false);
});

test("rejects a callback result after its issued control is cancelled", async () => {
  await fixture(async (request, invocation) => {
    const stop = new AbortController();
    const reason = new Error("cancel guarded candidate");
    const control = createIssuedResourceControlV1(invocation, "guarded-driver:cancel", 0, stop.signal);
    await expect(withGuardedCheckoutEditsV1(request, control, [edit], async candidate => {
      expect(await readFile(join(candidate.root, "art", "doc"), "utf8")).toBe("staged");
      stop.abort(reason);
      return "late";
    })).rejects.toBe(reason);
  });
});
